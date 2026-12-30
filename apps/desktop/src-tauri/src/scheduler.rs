use super::*;

pub(super) fn queued_task_for_start(
    queue: &[DownloadTask],
    id: DownloadId,
) -> Option<DownloadTask> {
    queue
        .iter()
        .find(|item| item.id == id && item.state == DownloadState::Queued)
        .cloned()
}

pub(super) fn start_next_queued(app: &tauri::AppHandle) {
    let state = app.state::<AppState>();
    let maximum = state
        .settings
        .lock()
        .map(|settings| settings.max_active_downloads.clamp(1, 20))
        .unwrap_or(0);
    let available = state
        .workers
        .lock()
        .map(|workers| maximum.saturating_sub(workers.len()))
        .unwrap_or(0);
    if available == 0 {
        return;
    }
    let queued = state
        .queue
        .lock()
        .map(|queue| {
            let mut queued = queue
                .iter()
                .filter(|task| task.state == DownloadState::Queued)
                .cloned()
                .collect::<Vec<_>>();
            queued.sort_by_key(|task| {
                (
                    std::cmp::Reverse(task.priority),
                    task.total.unwrap_or(u64::MAX),
                    task.created_at,
                )
            });

            queued
        })
        .unwrap_or_default();
    let mut slots = available;
    for task in queued {
        if let Some(kind) = classify_url(&task.source) {
            if start_download(app, &state, task, kind).is_ok() {
                slots -= 1;
                if slots == 0 {
                    break;
                }
            }
        }
    }
}
