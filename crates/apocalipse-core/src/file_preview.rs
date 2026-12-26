//! Watch a single-file download (MP4, MKV, …) while its parts still arrive.
//!
//! Parts download in parallel, so the partial file has the final size but holds
//! holes. The local server answers players with byte ranges and never sends a
//! byte the engine has not confirmed: a read that reaches a hole waits for it.
use anyhow::{bail, Result};
use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

/// Read per step; the file is closed again before the network write, so the
/// engine can always rename the finished file.
const STEP: u64 = 1 << 20;
const POLL: Duration = Duration::from_millis(400);
/// Give up when a hole has not been filled for this long.
const MAX_WAIT: Duration = Duration::from_secs(30 * 60);

/// What is on disk right now.
#[derive(Debug, Clone)]
pub struct FileView {
    /// `None` for the moment in which the finished file is being published.
    pub path: Option<PathBuf>,
    pub total: u64,
    pub block: u64,
    pub done: Vec<bool>,
}

/// Looks the task up again. `None` once it is gone or failed.
pub type FileSource = Arc<dyn Fn() -> Option<FileView> + Send + Sync>;

impl FileView {
    /// End of the confirmed bytes that follow `offset` without a hole.
    fn confirmed_until(&self, offset: u64) -> u64 {
        if self.block == 0 || self.path.is_none() {
            return offset;
        }
        let mut index = (offset / self.block) as usize;
        while self.done.get(index).copied().unwrap_or(false) {
            index += 1;
        }
        (index as u64 * self.block).min(self.total).max(offset)
    }

    fn has(&self, start: u64, end: u64) -> bool {
        self.confirmed_until(start) >= end.min(self.total)
    }

    fn read(&self, start: u64, length: u64) -> std::io::Result<Vec<u8>> {
        let path = self
            .path
            .as_ref()
            .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))?;
        let mut file = fs::File::open(path)?;
        file.seek(SeekFrom::Start(start))?;
        let mut bytes = vec![0; length as usize];
        file.read_exact(&mut bytes)?;
        Ok(bytes)
    }
}

fn is_mp4(extension: &str) -> bool {
    matches!(
        extension.to_ascii_lowercase().as_str(),
        "mp4" | "m4v" | "mov" | "m4a"
    )
}

/// Can a player start now? MP4 players need the index (`moov`) first; some files
/// keep it at the very end, which only arrives late.
pub fn check_start(view: &FileView, extension: &str) -> Result<()> {
    if view.total == 0 || !view.has(0, view.block.min(view.total)) {
        bail!("hls_preview_no_segment_yet");
    }
    if !is_mp4(extension) {
        return Ok(());
    }
    let mut offset = 0u64;
    for _ in 0..64 {
        if offset + 8 > view.total {
            return Ok(());
        }
        if !view.has(offset, offset + 16) {
            bail!("hls_preview_index_not_ready");
        }
        let header = view.read(offset, 16.min(view.total - offset))?;
        let mut size = u64::from(u32::from_be_bytes(header[..4].try_into()?));
        if size == 1 && header.len() == 16 {
            size = u64::from_be_bytes(header[8..16].try_into()?);
        } else if size == 0 {
            size = view.total - offset;
        }
        if size < 8 {
            // Not an MP4 structure after all: let the player decide.
            return Ok(());
        }
        let end = offset.saturating_add(size);
        if &header[4..8] == b"moov" {
            if view.has(offset, end) {
                return Ok(());
            }
            bail!("hls_preview_index_not_ready");
        }
        offset = end;
    }
    Ok(())
}

/// `bytes=a-b`, `bytes=a-` or `bytes=-n` as a half-open range.
fn parse_range(value: &str, total: u64) -> Option<(u64, u64)> {
    let (start, end) = value.strip_prefix("bytes=")?.split_once('-')?;
    let (start, end) = match (start.trim(), end.trim()) {
        ("", suffix) => (total.saturating_sub(suffix.parse().ok()?), total),
        (start, "") => (start.parse().ok()?, total),
        (start, end) => (
            start.parse().ok()?,
            end.parse::<u64>().ok()?.saturating_add(1).min(total),
        ),
    };
    (start < end).then_some((start, end))
}

async fn look(source: &FileSource) -> Option<FileView> {
    let source = source.clone();
    tokio::task::spawn_blocking(move || source())
        .await
        .ok()
        .flatten()
}

pub(crate) async fn serve(
    stream: TcpStream,
    source: FileSource,
    extension: &str,
    range: Option<&str>,
    head_only: bool,
) -> Result<()> {
    let (mut input, mut output) = stream.into_split();
    let Some(total) = look(&source).await.map(|view| view.total) else {
        output
            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .await?;
        return Ok(());
    };
    let (start, end) = match range {
        None => (0, total),
        Some(value) => match parse_range(value, total) {
            Some(range) => range,
            None => {
                let answer = format!(
                    "HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{total}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
                output.write_all(answer.as_bytes()).await?;
                return Ok(());
            }
        },
    };
    let content_type = match extension.to_ascii_lowercase().as_str() {
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        "ts" => "video/mp2t",
        "mp3" => "audio/mpeg",
        "m4a" => "audio/mp4",
        "mp4" | "m4v" | "mov" => "video/mp4",
        _ => "application/octet-stream",
    };
    let mut header = if range.is_some() {
        format!(
            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{}/{total}\r\n",
            end - 1
        )
    } else {
        "HTTP/1.1 200 OK\r\n".to_owned()
    };
    header.push_str(&format!(
        "Content-Type: {content_type}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        end - start
    ));
    output.write_all(header.as_bytes()).await?;
    if head_only {
        return Ok(());
    }
    let mut position = start;
    let mut waiting_since = Instant::now();
    let mut ignored = [0u8; 64];
    while position < end {
        let Some(view) = look(&source).await else {
            return Ok(());
        };
        let ready = view.confirmed_until(position).min(end);
        let length = (ready - position).min(STEP);
        let bytes = if length == 0 {
            None
        } else {
            // A failed read is the publishing rename: look again shortly.
            tokio::task::spawn_blocking(move || view.read(position, length).ok()).await?
        };
        match bytes {
            Some(bytes) => {
                output.write_all(&bytes).await?;
                position += bytes.len() as u64;
                waiting_since = Instant::now();
            }
            None if waiting_since.elapsed() > MAX_WAIT => return Ok(()),
            None => tokio::select! {
                _ = tokio::time::sleep(POLL) => {}
                read = input.read(&mut ignored) => {
                    // The player seeked or closed: stop waiting for this hole.
                    if read.map_or(true, |count| count == 0) {
                        return Ok(());
                    }
                }
            },
        }
    }
    output.shutdown().await.ok();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(bytes: &[u8], block: u64, done: &[bool]) -> (tempfile::TempDir, FileView) {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("video.mp4.part");
        fs::write(&path, bytes).unwrap();
        let view = FileView {
            path: Some(path),
            total: bytes.len() as u64,
            block,
            done: done.to_vec(),
        };
        (root, view)
    }

    fn atom(kind: &[u8; 4], size: u32) -> Vec<u8> {
        let mut out = size.to_be_bytes().to_vec();
        out.extend(kind);
        out.resize(size as usize, 0);
        out
    }

    #[test]
    fn bytes_stop_at_the_first_hole() {
        let (_root, view) = view(
            &[0; 95],
            10,
            &[true, true, false, true, true, true, true, true, true, true],
        );
        assert_eq!(view.confirmed_until(0), 20);
        assert_eq!(view.confirmed_until(15), 20);
        assert_eq!(view.confirmed_until(25), 25);
        assert_eq!(view.confirmed_until(30), 95);
    }

    #[test]
    fn an_mp4_starts_only_when_its_index_arrived() {
        let front = [atom(b"ftyp", 16), atom(b"moov", 64), atom(b"mdat", 240)].concat();
        let (_a, ready) = view(&front, 80, &[true, false, false, false]);
        assert!(check_start(&ready, "mp4").is_ok());
        let back = [atom(b"ftyp", 16), atom(b"mdat", 240), atom(b"moov", 64)].concat();
        let (_b, mut late) = view(&back, 80, &[true, true, false, false]);
        let error = check_start(&late, "mp4").unwrap_err().to_string();
        assert_eq!(error, "hls_preview_index_not_ready");
        late.done[3] = true;
        assert!(check_start(&late, "mp4").is_ok());
        late.done[0] = false;
        let error = check_start(&late, "mp4").unwrap_err().to_string();
        assert_eq!(error, "hls_preview_no_segment_yet");
    }

    #[test]
    fn ranges_are_parsed() {
        assert_eq!(parse_range("bytes=0-", 10), Some((0, 10)));
        assert_eq!(parse_range("bytes=2-4", 10), Some((2, 5)));
        assert_eq!(parse_range("bytes=-3", 10), Some((7, 10)));
        assert_eq!(parse_range("bytes=10-", 10), None);
        assert_eq!(parse_range("items=1-2", 10), None);
    }
}
