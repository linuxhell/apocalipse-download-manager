//! Work that must go on while the main window is released from memory.
use super::*;

/// Daily period in which downloads may run, as "HH:MM".
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct DownloadSchedule {
    pub enabled: bool,
    pub start: String,
    pub end: String,
}

fn minutes(value: &str) -> Option<u32> {
    let (hours, minutes) = value.split_once(':')?;
    let (hours, minutes) = (hours.parse::<u32>().ok()?, minutes.parse::<u32>().ok()?);
    (hours < 24 && minutes < 60).then_some(hours * 60 + minutes)
}

impl DownloadSchedule {
    fn allows(&self, now: u32) -> bool {
        let start = minutes(&self.start).unwrap_or(0);
        let end = minutes(&self.end).unwrap_or(23 * 60 + 59);
        if start <= end {
            (start..=end).contains(&now)
        } else {
            now >= start || now <= end
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Action {
    Pause(DownloadId),
    Resume(DownloadId),
}

/// Only tasks paused by the schedule are resumed by it.
fn schedule_actions(
    allowed: bool,
    tasks: &[(DownloadId, DownloadState)],
    paused: &mut HashSet<DownloadId>,
) -> Vec<Action> {
    let mut actions = Vec::new();
    for (id, state) in tasks {
        match state {
            DownloadState::Downloading if !allowed && paused.insert(*id) => {
                actions.push(Action::Pause(*id));
            }
            DownloadState::Paused if allowed && paused.remove(id) => {
                actions.push(Action::Resume(*id));
            }
            _ => {}
        }
    }
    actions
}

fn run_schedule(app: &tauri::AppHandle, paused: &mut HashSet<DownloadId>) {
    let state = app.state::<AppState>();
    let schedule = state
        .settings
        .lock()
        .ok()
        .and_then(|settings| settings.download_schedule.clone())
        .filter(|schedule| schedule.enabled);
    let Some(schedule) = schedule else {
        return;
    };
    let now = chrono::Local::now().time();
    let allowed =
        schedule.allows(chrono::Timelike::hour(&now) * 60 + chrono::Timelike::minute(&now));
    let tasks = match state.queue.lock() {
        Ok(queue) => queue
            .iter()
            .map(|task| (task.id, task.state.clone()))
            .collect::<Vec<_>>(),
        Err(_) => return,
    };
    for action in schedule_actions(allowed, &tasks, paused) {
        let result = match action {
            Action::Pause(id) => pause_download(app.clone(), app.state(), id),
            Action::Resume(id) => resume_download(app.clone(), app.state(), id),
        };
        if let Err(error) = result {
            diagnostic_log(
                &state,
                "WARN",
                "schedule.action_failed",
                &format!("action={action:?} {error}"),
            );
        }
    }
}

/// Last link already seen in the clipboard, exchanged with the page so that
/// neither side offers it twice nor misses one copied during the exchange.
static CLIPBOARD_BASELINE: Mutex<Option<String>> = Mutex::new(None);

pub(super) fn set_clipboard_baseline(link: Option<String>) {
    if let Ok(mut baseline) = CLIPBOARD_BASELINE.lock() {
        *baseline = link;
    }
}

#[tauri::command]
pub(super) fn take_clipboard_baseline() -> Option<String> {
    CLIPBOARD_BASELINE
        .lock()
        .ok()
        .and_then(|mut value| value.take())
}

fn clipboard_has_new_link(baseline: &mut Option<String>, link: Option<String>) -> bool {
    match (baseline.as_deref(), link) {
        (None, link) => {
            *baseline = Some(link.unwrap_or_default());
            false
        }
        (Some(seen), Some(link)) => !link.is_empty() && seen != link,
        (Some(_), None) => false,
    }
}

/// The open page watches the clipboard itself; without it, a new link opens
/// the window and the page then finds the link still different from the baseline.
fn watch_clipboard(app: &tauri::AppHandle) {
    if !window_memory::is_absent() {
        return;
    }
    let Ok(link) = read_clipboard_link(app.clone(), app.state()) else {
        return;
    };
    let new_link = match CLIPBOARD_BASELINE.lock() {
        Ok(mut baseline) => clipboard_has_new_link(&mut baseline, link),
        Err(_) => false,
    };
    if new_link {
        show_main_window(app);
    }
}

pub(super) fn start(app: &tauri::AppHandle) -> std::io::Result<()> {
    let app = app.clone();
    std::thread::Builder::new()
        .name("apocalipse-background".into())
        .spawn(move || {
            let mut paused = HashSet::new();
            let mut tick = 0_u32;
            loop {
                std::thread::sleep(Duration::from_millis(750));
                tick = tick.wrapping_add(1);
                if tick.is_multiple_of(7) {
                    run_schedule(&app, &mut paused);
                }
                let captures = app
                    .state::<AppState>()
                    .settings
                    .lock()
                    .map(|settings| settings.capture_clipboard)
                    .unwrap_or(false);
                if captures && window_memory::is_absent() {
                    // The page's own polling also reads it on the main thread.
                    let handle = app.clone();
                    let _ = app.run_on_main_thread(move || watch_clipboard(&handle));
                }
            }
        })
        .map(|_| ())
}

#[tauri::command]
pub(super) fn get_download_schedule(
    state: State<'_, AppState>,
) -> Result<Option<DownloadSchedule>, String> {
    Ok(state
        .settings
        .lock()
        .map_err(|error| error.to_string())?
        .download_schedule
        .clone())
}

#[tauri::command]
pub(super) fn set_download_schedule(
    state: State<'_, AppState>,
    schedule: DownloadSchedule,
) -> Result<(), String> {
    let mut settings = state.settings.lock().map_err(|error| error.to_string())?;
    settings.download_schedule = Some(schedule);
    save_settings(&state, &settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schedule(start: &str, end: &str) -> DownloadSchedule {
        DownloadSchedule {
            enabled: true,
            start: start.into(),
            end: end.into(),
        }
    }

    #[test]
    fn schedule_covers_same_day_and_overnight_periods() {
        let day = schedule("08:00", "18:30");
        assert!(day.allows(8 * 60) && day.allows(18 * 60 + 30));
        assert!(!day.allows(7 * 60 + 59) && !day.allows(18 * 60 + 31));
        let night = schedule("22:00", "06:00");
        assert!(night.allows(23 * 60) && night.allows(0) && night.allows(6 * 60));
        assert!(!night.allows(12 * 60));
        assert!(schedule("", "").allows(720));
    }

    #[test]
    fn schedule_resumes_only_what_it_paused() {
        let task = |state| {
            serde_json::from_value::<DownloadId>(serde_json::json!(uuid::Uuid::new_v4()))
                .map(|id| (id, state))
                .unwrap()
        };
        let mut tasks = vec![
            task(DownloadState::Downloading),
            task(DownloadState::Paused),
        ];
        let mut paused = HashSet::new();
        let first = tasks[0].0;
        assert_eq!(
            schedule_actions(false, &tasks, &mut paused),
            [Action::Pause(first)]
        );
        assert!(schedule_actions(false, &tasks, &mut paused).is_empty());
        tasks[0].1 = DownloadState::Paused;
        assert_eq!(
            schedule_actions(true, &tasks, &mut paused),
            [Action::Resume(first)]
        );
        assert!(schedule_actions(true, &tasks, &mut paused).is_empty());
    }

    #[test]
    fn clipboard_link_opens_the_window_only_when_it_changes() {
        let mut baseline = None;
        assert!(!clipboard_has_new_link(&mut baseline, Some("a".into())));
        assert!(!clipboard_has_new_link(&mut baseline, Some("a".into())));
        assert!(!clipboard_has_new_link(&mut baseline, None));
        assert!(clipboard_has_new_link(&mut baseline, Some("b".into())));
        // Untouched, so the page finds the same difference.
        assert_eq!(baseline.as_deref(), Some("a"));
    }
}
