//! The tray still needs timers for scheduled downloads, clipboard and browser handoffs.
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::WebviewWindow;

static BACKGROUND: AtomicBool = AtomicBool::new(false);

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

pub(super) fn page_ready(window: &WebviewWindow) {
    // Hidden startup can precede installation of the page's callback.
    notify_page(window, BACKGROUND.load(Ordering::Relaxed));
}
