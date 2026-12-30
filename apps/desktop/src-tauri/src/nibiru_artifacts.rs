//! Exact auxiliary paths for a single Xtreme destination; no directory sweeps.
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

pub fn paths(destination: &Path) -> Vec<PathBuf> {
    [
        ".nibiru-http.part.json.tmp",
        ".nibiru-http.part.json",
        ".nibiru-http.part",
        ".nibiru-http.json",
        ".nibiru-http.lock",
    ]
    .into_iter()
    .map(|suffix| {
        let mut name = destination.as_os_str().to_owned();
        name.push(suffix);
        PathBuf::from(name)
    })
    .collect()
}

fn same_destination(a: &Path, b: &Path) -> bool {
    fn resolved(path: &Path) -> PathBuf {
        fs::canonicalize(path).unwrap_or_else(|_| {
            path.parent()
                .and_then(|parent| fs::canonicalize(parent).ok())
                .zip(path.file_name())
                .map_or_else(|| path.to_path_buf(), |(parent, name)| parent.join(name))
        })
    }
    let a = resolved(a);
    let b = resolved(b);
    #[cfg(windows)]
    {
        a.to_string_lossy().replace('\\', "/").to_lowercase()
            == b.to_string_lossy().replace('\\', "/").to_lowercase()
    }
    #[cfg(not(windows))]
    {
        a == b
    }
}

/// Forgetting a task may discard its private resume state, but never state still
/// referenced by another queue entry. Completed payload files are never touched.
pub fn cleanup_if_unreferenced(destination: &Path, retained: &[PathBuf]) -> io::Result<bool> {
    if retained
        .iter()
        .any(|path| same_destination(destination, path))
    {
        return Ok(false);
    }
    cleanup(destination)?;
    if paths(destination).iter().any(|path| path.exists()) {
        return Err(io::Error::other("Xtreme auxiliary cleanup is incomplete"));
    }
    Ok(true)
}

fn remove_file(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
        Ok(metadata) if metadata.is_file() => fs::remove_file(path),
        Ok(_) => Err(io::Error::other(
            "refusing to remove a directory or symlink as an Xtreme sidecar",
        )),
    }
}

/// Wait for the engine to close its destination lock before removing resumable data.
/// Called on a blocking worker only after the task has been cancelled/removed.
pub fn cleanup(destination: &Path) -> io::Result<()> {
    let paths = paths(destination);
    if destination
        .parent()
        .is_some_and(|p| !p.as_os_str().is_empty() && !p.try_exists().unwrap_or(true))
    {
        return Ok(());
    }
    // Cleanup competes for exactly the same lease as writers, even when the
    // lock did not exist at entry. Never unlink a successor's lock.
    let mut attempts = 0;
    let lease = loop {
        match nibiru_xtreme::engine::DestinationLock::acquire(destination) {
            Ok(lease) => break lease,
            Err(error) if attempts < 39 && error.to_string().contains("already in use") => {
                attempts += 1;
                std::thread::sleep(Duration::from_millis(250));
            }
            Err(error) => return Err(io::Error::other(error.to_string())),
        }
    };
    for path in paths.iter().take(paths.len() - 1) {
        remove_file(path)?;
    }
    drop(lease);
    cleanup_metalink_staging(destination)
}

/// Let the native engine validate ownership and exact filenames inside its staging directory.
/// Never recursively delete an arbitrary directory, and keep unrelated files untouched.
fn cleanup_metalink_staging(destination: &Path) -> io::Result<()> {
    let stage = nibiru_xtreme::engine::metalink_staging_directory(destination);
    match fs::symlink_metadata(&stage) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
        Ok(metadata) if !metadata.is_dir() || metadata.file_type().is_symlink() => {
            return Err(io::Error::other("invalid Metalink staging directory"));
        }
        Ok(_) => {}
    }
    for attempt in 0..40 {
        let lock = paths(destination).pop().unwrap();
        match fs::symlink_metadata(&lock) {
            Ok(metadata) if !metadata.is_file() || metadata.file_type().is_symlink() => {
                return Err(io::Error::other("invalid Xtreme lock path"));
            }
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        match nibiru_xtreme::engine::cleanup_metalink_staging(destination) {
            Ok(()) => return Ok(()),
            Err(error) if attempt < 39 && error.to_string().contains("already in use") => {
                std::thread::sleep(Duration::from_millis(250));
            }
            Err(error) => return Err(io::Error::other(error.to_string())),
        }
    }
    Err(io::Error::other("Metalink staging is still in use"))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn root() -> PathBuf {
        // The clock alone is too coarse on Windows: parallel tests got the same directory and one
        // removed the files of another.
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "adm-sidecars-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn cleanup_removes_only_exact_sidecars_and_preserves_iso_and_neighbor() {
        let root = root();
        let dest = root.join("Windows11.iso");
        fs::write(&dest, b"completed iso").unwrap();
        let neighbor = root.join("Windows11.iso.other.nibiru-http.part");
        fs::write(&neighbor, b"unrelated").unwrap();
        for path in paths(&dest) {
            fs::write(path, b"").unwrap();
        }
        cleanup(&dest).unwrap();
        assert!(paths(&dest).iter().all(|path| !path.exists()));
        assert_eq!(fs::read(&dest).unwrap(), b"completed iso");
        assert!(neighbor.exists());
        cleanup(&dest).unwrap();
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn list_only_removal_cleans_old_partials_and_preserves_completed_installer() {
        let root = root();
        let destination = root.join("NordInstaller.exe");
        fs::write(&destination, b"completed installer").unwrap();
        for path in paths(&destination) {
            fs::write(path, b"old resume state").unwrap();
        }
        assert!(cleanup_if_unreferenced(&destination, &[]).unwrap());
        assert_eq!(fs::read(&destination).unwrap(), b"completed installer");
        assert!(paths(&destination).iter().all(|path| !path.exists()));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn list_only_removal_preserves_resume_state_used_by_a_retained_task() {
        let root = root();
        let destination = root.join("shared.exe");
        let part = paths(&destination)[2].clone();
        fs::write(&part, b"another task's verified blocks").unwrap();
        let alias = root.join(".").join("shared.exe");
        assert!(!cleanup_if_unreferenced(&destination, &[alias]).unwrap());
        assert_eq!(fs::read(part).unwrap(), b"another task's verified blocks");
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn retained_windows_destination_is_matched_without_case_sensitivity() {
        let root = root();
        let destination = root.join("Installer.EXE");
        let part = paths(&destination)[2].clone();
        fs::write(&part, b"keep").unwrap();
        assert!(!cleanup_if_unreferenced(&destination, &[root.join("installer.exe")]).unwrap());
        assert!(part.exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn metalink_cleanup_preserves_completed_payload_and_unrelated_files() {
        let root = root();
        let destination = root.join("sample.bin");
        let stage = nibiru_xtreme::engine::metalink_staging_directory(&destination);
        fs::create_dir(&stage).unwrap();
        fs::write(
            stage.join("owner.json"),
            br#"{"engine":"nibiru-metalink-v1"}"#,
        )
        .unwrap();
        let partial = stage.join(format!("mirror-{}.nibiru-http.part", "a".repeat(64)));
        fs::write(&partial, b"partial").unwrap();
        let neighbor = stage.join("unrelated.txt");
        fs::write(&neighbor, b"keep").unwrap();
        fs::write(&destination, b"complete").unwrap();
        assert!(!cleanup_if_unreferenced(&destination, &[destination.clone()]).unwrap());
        assert!(partial.exists());
        assert!(cleanup_if_unreferenced(&destination, &[]).unwrap());
        assert!(!partial.exists());
        assert_eq!(fs::read(&neighbor).unwrap(), b"keep");
        assert_eq!(fs::read(&destination).unwrap(), b"complete");
        fs::remove_file(neighbor).unwrap();
        cleanup(&destination).unwrap();
        assert!(!stage.exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cleanup_refuses_a_directory_at_a_sidecar_name() {
        let root = root();
        let dest = root.join("file.iso");
        let part = paths(&dest)[2].clone();
        fs::create_dir(&part).unwrap();
        fs::write(part.join("keep"), b"user file").unwrap();
        assert!(cleanup(&dest).is_err());
        assert!(part.join("keep").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cleanup_waits_for_the_engine_to_finish_writing_resume_state() {
        let root = root();
        let dest = root.join("active.iso");
        let files = paths(&dest);
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(files.last().unwrap())
            .unwrap();
        lock.try_lock().unwrap();
        fs::write(&files[2], b"partial data").unwrap();
        let target = dest.clone();
        let (started, ready) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || {
            started.send(()).unwrap();
            cleanup(&target)
        });
        ready.recv().unwrap();
        std::thread::sleep(Duration::from_millis(100));
        assert!(
            files[2].exists(),
            "partial removed while the engine still owns the lock"
        );
        fs::write(&files[1], b"last resume state from cancelled worker").unwrap();
        drop(lock);
        worker.join().unwrap().unwrap();
        assert!(paths(&dest).iter().all(|path| !path.exists()));
        fs::remove_dir_all(root).unwrap();
    }
}
