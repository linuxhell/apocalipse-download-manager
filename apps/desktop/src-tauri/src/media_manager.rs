use super::*;

pub(super) async fn run_adaptive_social_download(
    app: tauri::AppHandle,
    id: DownloadId,
    task: DownloadTask,
    mut cancellation: oneshot::Receiver<()>,
) {
    let Some(audio_url) = task.companion_audio_url.clone() else {
        return;
    };
    update_task(&app, id, true, |item| {
        item.state = DownloadState::Downloading;
        item.progress_percent = Some(0.0);
        item.resume_supported = Some(false);
    });
    let state = app.state::<AppState>();
    let ffmpeg = state
        .settings
        .lock()
        .map(|settings| {
            configured_tool(
                &settings.ffmpeg_path,
                if cfg!(windows) {
                    "ffmpeg.exe"
                } else {
                    "ffmpeg"
                },
            )
        })
        .unwrap_or_else(|_| {
            PathBuf::from(if cfg!(windows) {
                "ffmpeg.exe"
            } else {
                "ffmpeg"
            })
        });
    let identity = state
        .request_identities
        .lock()
        .ok()
        .and_then(|items| items.get(&id).cloned());
    let user_agent = identity
        .as_ref()
        .and_then(|value| value.user_agent.as_deref())
        .unwrap_or(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/152.0.0.0 Safari/537.36",
        );
    let mut headers = String::new();
    if let Some(referer) = task.referer.as_deref() {
        headers.push_str(&format!("Referer: {referer}\r\n"));
    }
    if let Some(cookie) = identity
        .as_ref()
        .and_then(|value| value.cookie_header.as_deref())
    {
        headers.push_str(&format!("Cookie: {cookie}\r\n"));
    }
    let temporary = task
        .destination
        .with_file_name(format!(".{id}.apocalipse-muxing.mp4"));
    let _ = fs::remove_file(&temporary);
    diagnostic_log(
        &state,
        "INFO",
        "adaptive_media.mux_start",
        &format!(
            "task={id} video={} audio={} destination={}",
            redact_url(&task.source),
            redact_url(&audio_url),
            task.destination.display()
        ),
    );
    let mut command = tokio::process::Command::new(ffmpeg);
    command.args(["-y", "-loglevel", "warning", "-user_agent", user_agent]);
    if !headers.is_empty() {
        command.args(["-headers", &headers]);
    }
    command.arg("-i").arg(&task.source);
    command.args(["-user_agent", user_agent]);
    if !headers.is_empty() {
        command.args(["-headers", &headers]);
    }
    command
        .arg("-i")
        .arg(&audio_url)
        .args([
            "-map",
            "0:v:0",
            "-map",
            "1:a:0",
            "-c:v",
            "copy",
            "-c:a",
            "aac",
            "-b:a",
            "192k",
            "-movflags",
            "+faststart",
        ])
        .arg(&temporary)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.as_std_mut().creation_flags(0x08000000);
    }
    let result = match command.spawn() {
        Ok(mut child) => {
            let stderr = child
                .stderr
                .take()
                .map(|stream| tauri::async_runtime::spawn(read_process_tail(stream, None)));
            let status = tokio::select! {
                biased;
                _ = &mut cancellation => { let _ = child.kill().await; None }
                value = child.wait() => value.ok(),
            };
            let error_text = match stderr {
                Some(output) => {
                    String::from_utf8_lossy(&output.await.unwrap_or_default()).into_owned()
                }
                None => String::new(),
            };
            match status {
                Some(status) if status.success() && temporary.is_file() => {
                    fs::rename(&temporary, &task.destination).map_err(|error| error.to_string())
                }
                Some(status) => Err(external_error_detail(&error_text, status.code())),
                None => Err("cancelled".to_owned()),
            }
        }
        Err(error) => Err(format!("ffmpeg_unavailable: {error}")),
    };
    let _ = fs::remove_file(&temporary);
    match result {
        Ok(()) => {
            let size = fs::metadata(&task.destination)
                .map(|value| value.len())
                .unwrap_or_default();
            diagnostic_log(
                &state,
                "INFO",
                "adaptive_media.mux_completed",
                &format!("task={id} bytes={size}"),
            );
            update_task(&app, id, true, |item| {
                item.received = size;
                item.total = Some(size);
                item.progress_percent = Some(100.0);
                item.state = DownloadState::Completed;
                item.completed_at = Some(epoch_seconds());
            });
        }
        Err(message) if message == "cancelled" => {
            update_task(&app, id, true, |item| item.state = DownloadState::Paused);
        }
        Err(message) => {
            diagnostic_log(
                &state,
                "ERROR",
                "adaptive_media.mux_failed",
                &format!("task={id} error={message}"),
            );
            update_task(&app, id, true, |item| {
                item.state = DownloadState::Failed { message }
            });
        }
    }
    if let Ok(mut workers) = state.workers.lock() {
        workers.remove(&id);
    }
    start_next_queued(&app);
}

pub(super) async fn finalize_media_page_download(
    app: &tauri::AppHandle,
    id: DownloadId,
    requested_destination: &Path,
    work_directory: &Path,
) -> Result<(), String> {
    let workspace = work_directory.to_path_buf();
    let requested = requested_destination.to_path_buf();
    let (destination, size) = tokio::task::spawn_blocking(move || {
        apocalipse_core::external_output::commit(&workspace, &requested)
    })
    .await
    .map_err(|error| error.to_string())?
    .map_err(|error| error.to_string())?;
    update_task(app, id, true, |item| {
        item.destination = destination.clone();
        item.received = size;
        item.total = Some(size);
    });
    diagnostic_log(
        &app.state::<AppState>(),
        "INFO",
        "external.output_committed",
        &format!(
            "task={id} bytes={size} destination={}",
            destination.display()
        ),
    );
    Ok(())
}

pub(super) fn is_previewable_video_path(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
        return false;
    };
    let lower = name.to_ascii_lowercase();
    let payload_name = lower.strip_suffix(".part").unwrap_or(&lower);
    Path::new(payload_name)
        .extension()
        .and_then(|value| value.to_str())
        .is_some_and(|extension| {
            matches!(
                extension,
                "mp4"
                    | "mkv"
                    | "webm"
                    | "avi"
                    | "mov"
                    | "m4v"
                    | "ts"
                    | "mp3"
                    | "m4a"
                    | "aac"
                    | "flac"
                    | "wav"
                    | "ogg"
                    | "opus"
                    | "wma"
            )
        })
}

pub(super) fn find_video_file(root: &Path, depth: usize) -> Option<PathBuf> {
    if depth > 6 {
        return None;
    }
    let mut best: Option<(u64, PathBuf)> = None;
    for entry in fs::read_dir(root).ok()?.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(candidate) = find_video_file(&path, depth + 1) {
                if let Ok(metadata) = candidate.metadata() {
                    let size = metadata.len();
                    if best.as_ref().is_none_or(|(current, _)| size > *current) {
                        best = Some((size, candidate));
                    }
                }
            }
        } else if is_previewable_video_path(&path) {
            if let Ok(metadata) = path.metadata() {
                let size = metadata.len();
                if best.as_ref().is_none_or(|(current, _)| size > *current) {
                    best = Some((size, path));
                }
            }
        }
    }
    best.filter(|(size, _)| *size > 0).map(|(_, path)| path)
}

pub(super) fn find_named_file(root: &Path, expected_name: &str, depth: usize) -> Option<PathBuf> {
    if depth > 8 {
        return None;
    }
    for entry in fs::read_dir(root).ok()?.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_named_file(&path, expected_name, depth + 1) {
                return Some(found);
            }
        } else if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case(expected_name))
        {
            return Some(path);
        }
    }
    None
}
