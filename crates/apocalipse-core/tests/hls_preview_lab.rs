//! End-to-end check with real ffmpeg/ffprobe: a player reads the preview while
//! segments keep arriving, and gets every frame once the download ends.
//! Run with: HLS_LAB=/path/with/ts-and-fmp4 cargo test --test hls_preview_lab -- --ignored
use apocalipse_core::hls_preview::{ffprobe, Server};
use std::{fs, path::PathBuf, time::Duration};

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

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "needs ffmpeg, ffprobe and HLS_LAB"]
async fn mpeg_ts_preview_plays_everything() {
    play_while_downloading("ts", None).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "needs ffmpeg, ffprobe and HLS_LAB"]
async fn fmp4_preview_plays_everything() {
    play_while_downloading("fmp4", Some("_init.mp4")).await;
}
