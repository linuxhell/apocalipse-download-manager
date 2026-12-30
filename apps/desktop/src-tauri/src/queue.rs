use super::*;

pub(super) fn load_queue(
    store: &apocalipse_core::queue_store::QueueStore,
    auto: bool,
) -> Result<(Vec<DownloadTask>, Vec<serde_json::Value>), String> {
    let mut queue = store.load().map_err(|error| error.to_string())?;
    let mut recovery = Vec::new();
    for task in &mut queue {
        if matches!(
            task.state,
            DownloadState::Downloading | DownloadState::Inspecting | DownloadState::Verifying
        ) {
            // Never turn an interrupted verification or a live stream into a new transfer.
            let restart = auto
                && task.state == DownloadState::Downloading
                && !task.is_live
                && task.xtreme_gid.is_some()
                && matches!(
                    classify_url(&task.source),
                    Some(DownloadKind::Http | DownloadKind::Ftp)
                );
            task.state = if restart {
                DownloadState::Queued
            } else {
                DownloadState::Paused
            };
            task.download_speed = Some(0);
            task.upload_speed = Some(0);
            recovery.push(serde_json::json!({"id":task.id,"name":task.destination.file_name().unwrap_or_default().to_string_lossy(),"queued":restart,"bytes":task.received}));
        }
    }
    if !recovery.is_empty() {
        store.save(&queue).map_err(|e| e.to_string())?;
    }
    Ok((queue, recovery))
}

pub(super) fn restored_xtreme_task_map(queue: &[DownloadTask]) -> HashMap<DownloadId, String> {
    queue
        .iter()
        .filter(|task| task.state != DownloadState::Completed)
        .filter_map(|task| task.xtreme_gid.clone().map(|gid| (task.id, gid)))
        .collect()
}

pub(super) fn save_queue(state: &AppState, queue: &[DownloadTask]) -> Result<(), String> {
    let result = state
        .queue_store
        .save(queue)
        .map_err(|error| error.to_string());
    record_persistence_result(state, "queue", &result);
    state.diagnostics.record("queue.persisted", if result.is_ok() { "INFO" } else { "ERROR" }, None, None,
        serde_json::json!({"ok":result.is_ok(),"taskCount":queue.len(),"taskRefs":queue.iter().take(24).map(|t|t.id.to_string()).collect::<Vec<_>>(),"truncated":queue.len()>24}));
    result
}

pub(super) fn record_persistence_result(
    state: &AppState,
    component: &str,
    result: &Result<(), String>,
) {
    state.runtime_health.persistence(component, result);
    if let Err(error) = result {
        diagnostic_log(
            state,
            "ERROR",
            "persistence.save_failed",
            &format!("component={component} error={error}"),
        );
    }
}

// Background state changes may continue, but every failure is recorded by save_queue.
pub(super) fn save_queue_in_background(state: &AppState, queue: &[DownloadTask]) {
    if save_queue(state, queue).is_err() {
        state.diagnostics.record(
            "queue.persistence_degraded",
            "ERROR",
            None,
            None,
            serde_json::json!({"reason":"save_failed","retry":"next_state_change"}),
        );
    }
}

pub(super) fn reorder_queue_subset(
    queue: &mut [DownloadTask],
    ids: &[DownloadId],
) -> Result<(), String> {
    if ids.len() < 2 {
        return Ok(());
    }
    let requested = ids.iter().cloned().collect::<HashSet<_>>();
    if requested.len() != ids.len() {
        return Err("duplicate_download_id_in_order".to_owned());
    }
    let positions = queue
        .iter()
        .enumerate()
        .filter_map(|(index, task)| requested.contains(&task.id).then_some(index))
        .collect::<Vec<_>>();
    if positions.len() != ids.len() {
        return Err("download_not_found".to_owned());
    }
    let tasks = queue
        .iter()
        .filter(|task| requested.contains(&task.id))
        .map(|task| (task.id, task.clone()))
        .collect::<HashMap<_, _>>();
    for (position, id) in positions.into_iter().zip(ids.iter()) {
        queue[position] = tasks
            .get(id)
            .cloned()
            .ok_or_else(|| "download_not_found".to_owned())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recovery_keeps_manual_pauses_and_live_transfers_out_of_auto_resume() {
        let dir = tempfile::tempdir().unwrap();
        let store = apocalipse_core::queue_store::QueueStore::open(
            &dir.path().join("queue.json"),
            legacy_engine::migrate,
        )
        .unwrap();
        let mut task = DownloadTask::new("https://example.org/file", "file");
        task.state = DownloadState::Downloading;
        task.xtreme_gid = Some("abc".into());
        for (auto, live, state, expected) in [
            (
                false,
                false,
                DownloadState::Downloading,
                DownloadState::Paused,
            ),
            (
                true,
                false,
                DownloadState::Downloading,
                DownloadState::Queued,
            ),
            (
                true,
                true,
                DownloadState::Downloading,
                DownloadState::Paused,
            ),
            (true, false, DownloadState::Verifying, DownloadState::Paused),
            (true, false, DownloadState::Paused, DownloadState::Paused),
        ] {
            task.state = state.clone();
            task.is_live = live;
            store.save(&[task.clone()]).unwrap();
            let (queue, report) = load_queue(&store, auto).unwrap();
            assert_eq!(queue[0].state, expected);
            assert_eq!(report.is_empty(), state == DownloadState::Paused);
            assert_eq!(store.load().unwrap()[0].state, expected);
        }
    }
}
