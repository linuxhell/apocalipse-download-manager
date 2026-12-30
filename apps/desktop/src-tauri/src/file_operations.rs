use super::*;

pub(super) fn destination_key(path: &Path) -> String {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    let value = normalized.to_string_lossy().into_owned();
    if cfg!(any(windows, target_os = "macos")) {
        value.to_lowercase()
    } else {
        value
    }
}

pub(super) fn destination_exists(path: &Path) -> bool {
    // Do not reuse dangling symlinks or paths we cannot inspect.
    !matches!(fs::symlink_metadata(path), Err(error) if error.kind() == std::io::ErrorKind::NotFound)
}

pub(super) fn unique_destination_with_queue(
    directory: &Path,
    file_name: &str,
    queue: &[DownloadTask],
) -> Result<PathBuf, String> {
    let reserved = queue
        .iter()
        .flat_map(|task| {
            [
                destination_key(&task.destination),
                destination_key(&partial_path(&task.destination)),
            ]
        })
        .collect::<HashSet<_>>();
    let path = Path::new(file_name);
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("download");
    let extension = path.extension().and_then(|value| value.to_str());
    for index in 0..10_000 {
        let candidate_name = if index == 0 {
            file_name.to_owned()
        } else {
            match extension {
                Some(extension) => format!("{stem} ({index}).{extension}"),
                None => format!("{stem} ({index})"),
            }
        };
        let candidate = directory.join(candidate_name);
        let partial = partial_path(&candidate);
        if !reserved.contains(&destination_key(&candidate))
            && !reserved.contains(&destination_key(&partial))
            && !destination_exists(&candidate)
            && !destination_exists(&partial)
            && !destination_exists(&apocalipse_core::chunk_directory(&candidate))
        {
            return Ok(candidate);
        }
    }
    // Never fall back to an unchecked name or silently discard its extension.
    Err("download_destination_names_exhausted".to_owned())
}

pub(super) fn unique_destination(directory: &Path, file_name: &str) -> Result<PathBuf, String> {
    unique_destination_with_queue(directory, file_name, &[])
}

pub(super) fn reserve_queued_task(
    queue: &mut Vec<DownloadTask>,
    task: &mut DownloadTask,
    reject_active_duplicate: bool,
) -> Result<(), String> {
    if reject_active_duplicate {
        let torrent_task = matches!(
            classify_url(&task.source),
            Some(DownloadKind::Torrent | DownloadKind::Magnet)
        );
        if let Some(existing) = queue.iter().find(|existing| {
            existing.source == task.source
                && (torrent_task
                    || !matches!(
                        existing.state,
                        DownloadState::Completed | DownloadState::Failed { .. }
                    ))
        }) {
            return Err(format!("duplicate_active_download:{}", existing.id));
        }
    }
    let directory = task.destination.parent().unwrap_or_else(|| Path::new("."));
    let file_name = task
        .destination
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "invalid_file_name".to_owned())?;
    task.destination = unique_destination_with_queue(directory, file_name, queue)?;
    queue.push(task.clone());
    Ok(())
}

pub(super) fn extract_zip_archive(bytes: &[u8], destination: &Path) -> Result<(), String> {
    let cursor = std::io::Cursor::new(bytes);
    let mut archive = zip::ZipArchive::new(cursor).map_err(|error| error.to_string())?;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|error| error.to_string())?;
        let Some(relative) = entry.enclosed_name() else {
            return Err("release_archive_contains_unsafe_path".to_owned());
        };
        let target = destination.join(relative);
        if entry.is_dir() {
            fs::create_dir_all(&target).map_err(|error| error.to_string())?;
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let mut output = fs::File::create(&target).map_err(|error| error.to_string())?;
        std::io::copy(&mut entry, &mut output).map_err(|error| error.to_string())?;
    }
    Ok(())
}

#[cfg(unix)]
pub(super) fn extract_tar_archive(
    bytes: &[u8],
    asset_name: &str,
    destination: &Path,
) -> Result<(), String> {
    let archive_path = destination.join(asset_name);
    fs::write(&archive_path, bytes).map_err(|error| error.to_string())?;
    let listing = Command::new("tar")
        .arg("-tf")
        .arg(&archive_path)
        .output()
        .map_err(|error| error.to_string())?;
    if !listing.status.success() {
        return Err(String::from_utf8_lossy(&listing.stderr).trim().to_owned());
    }
    for entry in String::from_utf8_lossy(&listing.stdout).lines() {
        let path = Path::new(entry);
        if path.is_absolute()
            || path.components().any(|component| {
                matches!(
                    component,
                    std::path::Component::ParentDir | std::path::Component::Prefix(_)
                )
            })
        {
            return Err("release_archive_contains_unsafe_path".to_owned());
        }
    }
    let status = Command::new("tar")
        .arg("-xf")
        .arg(&archive_path)
        .arg("-C")
        .arg(destination)
        .status()
        .map_err(|error| error.to_string())?;
    let _ = fs::remove_file(&archive_path);
    status
        .success()
        .then_some(())
        .ok_or_else(|| "release_extraction_failed".to_owned())
}

pub(super) fn extract_release_archive(
    bytes: &[u8],
    asset_name: &str,
    destination: &Path,
) -> Result<(), String> {
    let lower = asset_name.to_ascii_lowercase();
    if lower.ends_with(".zip") {
        return extract_zip_archive(bytes, destination);
    }
    #[cfg(unix)]
    if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") || lower.ends_with(".tar.xz") {
        return extract_tar_archive(bytes, asset_name, destination);
    }
    Err(format!("unsupported_release_archive:{asset_name}"))
}
