//! End-to-end check with real ffmpeg/ffprobe: a player reads the preview while
//! segments keep arriving, and gets every frame once the download ends.
//! Run with: HLS_LAB=/path/with/ts-and-fmp4 cargo test --test hls_preview_lab -- --ignored
use apocalipse_core::hls_preview::{ffprobe, Server};
use std::{fs, path::PathBuf, time::Duration};

/// The preview server is shared by the whole process, so it must not live on the
/// runtime of whichever test happens to start it (the app has a single runtime).
fn runtime() -> &'static tokio::runtime::Runtime {
    static RUNTIME: std::sync::OnceLock<tokio::runtime::Runtime> = std::sync::OnceLock::new();
    RUNTIME.get_or_init(|| tokio::runtime::Runtime::new().unwrap())
}

async fn play_while_downloading(kind: &str, init: Option<&str>) {
    let lab = PathBuf::from(std::env::var("HLS_LAB").unwrap()).join(kind);
    let root = tempfile::tempdir().unwrap();
    let workspace = root.path().join("work");
    let stream = workspace.join("apocalipse-media").join("0__avc1_1000_");
    fs::create_dir_all(&stream).unwrap();
    if let Some(init) = init {
        fs::copy(lab.join(init), stream.join("_init.mp4")).unwrap();
    }
    let mut segments: Vec<_> = fs::read_dir(&lab)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| matches!(p.extension().and_then(|e| e.to_str()), Some("ts" | "m4s")))
        .collect();
    segments.sort_by_key(|p| {
        p.file_stem()
            .unwrap()
            .to_str()
            .unwrap()
            .parse::<u64>()
            .unwrap()
    });
    let total = segments.len();
    // The first three are already downloaded when the user presses Preview.
    for segment in &segments[..3] {
        fs::copy(segment, stream.join(segment.file_name().unwrap())).unwrap();
    }
    let server = Server::get().await.unwrap();
    let url = server
        .open(
            kind,
            workspace.clone(),
            root.path().join("cache"),
            ffprobe("ffprobe".into()),
        )
        .await
        .unwrap();
    let output = root.path().join(format!("played-{kind}.mkv"));
    let player = tokio::process::Command::new("ffmpeg")
        .args(["-v", "error", "-y", "-i", &url, "-map", "0", "-c", "copy"])
        .arg(&output)
        .spawn()
        .unwrap();
    for segment in &segments[3..] {
        tokio::time::sleep(Duration::from_millis(700)).await;
        let name = segment.file_name().unwrap();
        let temporary = stream.join(format!("{}.tmp", name.to_str().unwrap()));
        fs::copy(segment, &temporary).unwrap();
        fs::rename(&temporary, stream.join(name)).unwrap();
    }
    server.finish(kind);
    fs::remove_dir_all(&workspace).unwrap();
    let status = tokio::time::timeout(Duration::from_secs(60), player.wait_with_output())
        .await
        .unwrap()
        .unwrap();
    assert!(status.status.success());
    let probe = std::process::Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "csv=p=0",
        ])
        .arg(&output)
        .output()
        .unwrap();
    let duration: f64 = String::from_utf8_lossy(&probe.stdout)
        .trim()
        .parse()
        .unwrap();
    eprintln!("{kind}: {total} segments, played {duration:.2}s");
    assert!((duration - 20.0).abs() < 0.6, "played {duration}s of 20s");
}

#[test]
#[ignore = "needs ffmpeg, ffprobe and HLS_LAB"]
fn mpeg_ts_preview_plays_everything() {
    runtime().block_on(play_while_downloading("ts", None));
}

#[test]
#[ignore = "needs ffmpeg, ffprobe and HLS_LAB"]
fn fmp4_preview_plays_everything() {
    runtime().block_on(play_while_downloading("fmp4", Some("_init.mp4")));
}

/// Parts arrive out of order and the partial file is renamed at the end, as the
/// engine does; the player must still get the exact file.
#[test]
fn a_file_with_holes_is_served_byte_for_byte() {
    runtime().block_on(serve_file_with_holes());
}

async fn serve_file_with_holes() {
    use apocalipse_core::file_preview::{FileSource, FileView};
    use std::{
        io::{Seek, SeekFrom, Write},
        sync::{Arc, Mutex},
    };
    const BLOCK: usize = 64 * 1024;
    let original: Vec<u8> = (0..BLOCK * 9 + 777).map(|i| (i * 31 % 251) as u8).collect();
    let root = tempfile::tempdir().unwrap();
    let part = root.path().join("video.webm.part");
    let published = root.path().join("video.webm");
    fs::File::create(&part)
        .unwrap()
        .set_len(original.len() as u64)
        .unwrap();
    let state = Arc::new(Mutex::new(FileView {
        path: Some(part.clone()),
        total: original.len() as u64,
        block: BLOCK as u64,
        done: vec![false; 10],
    }));
    let write = |index: usize| {
        let mut file = fs::OpenOptions::new().write(true).open(&part).unwrap();
        file.seek(SeekFrom::Start((index * BLOCK) as u64)).unwrap();
        let end = ((index + 1) * BLOCK).min(original.len());
        file.write_all(&original[index * BLOCK..end]).unwrap();
        state.lock().unwrap().done[index] = true;
    };
    let shared = state.clone();
    let source: FileSource = Arc::new(move || Some(shared.lock().unwrap().clone()));
    let server = Server::get().await.unwrap();
    assert!(server
        .open_file("file", "webm", source.clone())
        .await
        .is_err());
    write(0);
    let url = server.open_file("file", "webm", source).await.unwrap();
    let whole = tokio::spawn({
        let url = url.clone();
        async move { reqwest::get(url).await.unwrap().bytes().await.unwrap() }
    });
    let tail = tokio::spawn({
        let url = url.clone();
        async move {
            let response = reqwest::Client::new()
                .get(url)
                .header("Range", "bytes=589000-")
                .send()
                .await
                .unwrap();
            assert_eq!(response.status(), 206);
            response.bytes().await.unwrap()
        }
    });
    for index in [5, 9, 1, 8, 3, 2, 7, 4, 6] {
        tokio::time::sleep(Duration::from_millis(120)).await;
        write(index);
    }
    state.lock().unwrap().path = None;
    fs::rename(&part, &published).unwrap();
    state.lock().unwrap().path = Some(published);
    assert!(whole.await.unwrap() == original);
    assert!(tail.await.unwrap() == original[589000..]);
}
