//! Memory use of the main window while ADM works from the tray.
//!
//! The queue, engines, schedule and browser bridge live in this process. The
//! page is only a view, so once hidden it is destroyed together with its
//! WebView processes and built again when somebody needs it.
use super::*;
use std::sync::atomic::AtomicBool;
use tauri::WebviewWindow;

static BACKGROUND: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    Absent,
    /// Being built, or built and not painted yet: showing it would flash white.
    Loading,
    Ready,
    Closing,
}

struct Page {
    phase: Phase,
    /// Reveal the window as soon as the page has painted.
    reveal: bool,
    /// Somebody asked for the window while it was being destroyed.
    reopen: bool,
    listening: bool,
    events: Vec<(String, serde_json::Value)>,
    generation: u64,
}

#[derive(PartialEq, Eq, Debug)]
enum Request {
    Build(u64),
    Wait,
    Present,
}

impl Page {
    const fn new() -> Self {
        Self {
            phase: Phase::Absent,
            reveal: false,
            reopen: false,
            listening: false,
            events: Vec::new(),
            generation: 0,
        }
    }

    fn request(&mut self, reveal: bool) -> Request {
        self.reveal |= reveal;
        match self.phase {
            Phase::Absent => {
                self.phase = Phase::Loading;
                self.generation += 1;
                Request::Build(self.generation)
            }
            Phase::Loading => Request::Wait,
            Phase::Ready => Request::Present,
            Phase::Closing => {
                self.reopen = true;
                Request::Wait
            }
        }
    }

    /// Returns whether the window has to be shown now.
    fn painted(&mut self) -> bool {
        if self.phase != Phase::Loading {
            return false;
        }
        self.phase = Phase::Ready;
        self.reveal
    }

    fn release(&mut self) -> bool {
        if self.phase != Phase::Ready {
            return false;
        }
        self.phase = Phase::Closing;
        self.reveal = false;
        self.listening = false;
        true
    }

    /// Returns whether the window has to be built again.
    fn destroyed(&mut self) -> bool {
        self.phase = Phase::Absent;
        self.listening = false;
        std::mem::take(&mut self.reopen)
    }
}

static PAGE: Mutex<Page> = Mutex::new(Page::new());

fn page() -> std::sync::MutexGuard<'static, Page> {
    PAGE.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub(super) fn is_absent() -> bool {
    page().phase == Phase::Absent
}

/// Shows the main window, building it first if it was released.
pub(super) fn open(app: &tauri::AppHandle) {
    let request = page().request(true);
    match request {
        Request::Build(generation) => build(app, generation),
        Request::Wait => {}
        Request::Present => present(app),
    }
}

/// Loads the page without showing it.
pub(super) fn load_hidden(app: &tauri::AppHandle) {
    let request = page().request(false);
    if let Request::Build(generation) = request {
        BACKGROUND.store(true, Ordering::Relaxed);
        build(app, generation);
    }
}

fn build(app: &tauri::AppHandle, generation: u64) {
    let app = app.clone();
    // On Windows a WebView built inside an event handler deadlocks.
    std::thread::spawn(move || {
        let result = match app.config().app.windows.first() {
            Some(config) => WebviewWindowBuilder::from_config(&app, config)
                .and_then(|builder| builder.build())
                .map(|_| ())
                .map_err(|error| error.to_string()),
            None => Err("main_window_config_missing".to_owned()),
        };
        if let Err(error) = result {
            let again = page().destroyed();
            diagnostic_log(
                &app.state::<AppState>(),
                "ERROR",
                "window.create_failed",
                &format!("retry={again} {error}"),
            );
            return;
        }
        apply_window_icon(&app);
        // Safety net for a page that never reports its first paint.
        std::thread::sleep(Duration::from_secs(5));
        let reveal = {
            let mut page = page();
            page.generation == generation && page.painted()
        };
        if reveal {
            present(&app);
        } else if let Some(window) = app.get_webview_window("main") {
            // A hidden page may never paint; it still has to know it is hidden.
            notify_page(&window, BACKGROUND.load(Ordering::Relaxed));
        }
    });
}

/// The page painted for the first time.
pub(super) fn painted(app: &tauri::AppHandle, window: &WebviewWindow) {
    // Hidden startup can precede installation of the page's callback.
    notify_page(window, BACKGROUND.load(Ordering::Relaxed));
    let reveal = page().painted();
    if reveal {
        present(app);
    }
}

/// The user closed the window to the tray: a late first paint must not reopen it.
pub(super) fn closed_to_tray() {
    page().reveal = false;
}

/// Called by the hidden page once nothing in it would be lost.
#[tauri::command]
pub(super) fn release_main_window(
    app: tauri::AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
    last_clipboard_link: Option<String>,
) -> Result<bool, String> {
    if window.label() != "main"
        || window.is_visible().unwrap_or(true)
        || window.is_minimized().unwrap_or(true)
    {
        return Ok(false);
    }
    let handoff_waiting = !state
        .bridge_pending
        .lock()
        .map_err(|error| error.to_string())?
        .is_empty()
        || !state
            .browser_assisted_pending
            .lock()
            .map_err(|error| error.to_string())?
            .is_empty();
    if handoff_waiting || !page().release() {
        return Ok(false);
    }
    background_tasks::set_clipboard_baseline(last_clipboard_link);
    diagnostic_log(&state, "INFO", "window.released", "reason=tray");
    std::thread::spawn(move || {
        // Let the page receive this answer before its WebView goes away.
        std::thread::sleep(Duration::from_millis(100));
        if let Err(error) = window.destroy() {
            page().phase = Phase::Ready;
            diagnostic_log(
                &app.state::<AppState>(),
                "WARN",
                "window.release_failed",
                &error.to_string(),
            );
        }
    });
    Ok(true)
}

pub(super) fn destroyed(app: &tauri::AppHandle) {
    let reopen = page().destroyed();
    if reopen {
        open(app);
    }
}

/// Sends an event to the page, or keeps it until a page is there to listen.
pub(super) fn emit(app: &tauri::AppHandle, name: &str, payload: impl Serialize) {
    let payload = serde_json::to_value(payload).unwrap_or_default();
    {
        let mut page = page();
        if !page.listening {
            if page.events.len() < 20 {
                page.events.push((name.to_owned(), payload));
            }
            return;
        }
    }
    let _ = app.emit(name, payload);
}

/// The page registered its listeners and collects what it missed.
#[tauri::command]
pub(super) fn take_page_events() -> Vec<(String, serde_json::Value)> {
    let mut page = page();
    page.listening = true;
    std::mem::take(&mut page.events)
}

pub(super) fn sync(window: &WebviewWindow) {
    if let (Ok(visible), Ok(minimized)) = (window.is_visible(), window.is_minimized()) {
        set_background(window, !visible || minimized);
    }
}

pub(super) fn set_background(window: &WebviewWindow, background: bool) {
    if BACKGROUND.swap(background, Ordering::Relaxed) == background {
        return;
    }
    notify_page(window, background);
    #[cfg(windows)]
    {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
        };
        use windows_core::Interface;
        // SAFETY: Tauri executes this callback on the WebView's UI thread.
        // No COM object escapes the callback. Older runtimes can lack v19.
        let _ = window.with_webview(move |webview| unsafe {
            if let Ok(core) = webview.controller().CoreWebView2() {
                if let Ok(view) = core.cast::<ICoreWebView2_19>() {
                    let level = if background {
                        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
                    } else {
                        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
                    };
                    let _ = view.SetMemoryUsageTargetLevel(level);
                }
            }
        });
    }
}

fn notify_page(window: &WebviewWindow, background: bool) {
    let _ = window.eval(if background {
        "window.setAdmBackground?.(true)"
    } else {
        "window.setAdmBackground?.(false)"
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_released_window_is_built_once_and_shown_after_painting() {
        let mut page = Page::new();
        assert_eq!(page.request(true), Request::Build(1));
        // The browser bridge asks for the window three times in a row.
        assert_eq!(page.request(true), Request::Wait);
        assert!(!page.release());
        assert!(page.painted());
        assert!(!page.painted());
        assert_eq!(page.request(true), Request::Present);
    }

    #[test]
    fn a_request_during_release_builds_the_window_again() {
        let mut page = Page::new();
        page.request(false);
        assert!(!page.painted(), "hidden startup stays hidden");
        assert!(page.release());
        assert!(!page.release());
        assert_eq!(page.request(true), Request::Wait);
        assert!(page.destroyed());
        assert_eq!(page.request(true), Request::Build(2));
        assert!(page.painted());
        assert!(page.release());
        assert!(!page.destroyed());
    }
}
