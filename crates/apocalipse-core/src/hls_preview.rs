//! Watch an HLS download while it is still downloading.
//!
//! N_m3u8DL-RE keeps every stream in its own folder of numbered, already
//! decrypted segments (`00000.ts`, `00001.ts`, … plus `_init.mp4` for fMP4).
//! A preview session links the contiguous run of finished segments into a
//! private cache (hard links: no extra disk space, and they survive the engine
//! deleting its folder) and serves them on 127.0.0.1. When the engine's own
//! list of segments is known, players get the whole video as a normal playlist
//! and a request for a segment that is still missing waits for it. (VLC treats
//! a growing playlist as a live broadcast: it starts near the end and shows
//! nothing while there are only a few segments.) Otherwise it is a growing EVENT
//! playlist. Any player that plays HLS from a URL (VLC, mpv, PotPlayer) can then
//! start at the first segment while the rest keeps downloading; the playlist is
//! closed with `#EXT-X-ENDLIST` once the download ends.
use crate::file_preview::{self, FileSource};
use anyhow::{bail, Context, Result};
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock},
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

/// Segments probed per playlist request, so a player that opens the preview
/// late (hundreds of finished segments) gets a first answer quickly; the
/// playlist grows on its next refreshes.
const PROBES_PER_REQUEST: usize = 24;
/// A finished session whose player went quiet is removed after this long.
const IDLE_AFTER_END: Duration = Duration::from_secs(10 * 60);
/// An unfinished session nobody has asked for in this long is removed too.
const IDLE_WHILE_RUNNING: Duration = Duration::from_secs(60 * 60);
/// How long opening a preview waits for every stream to start.
const STREAMS_WAIT: Duration = Duration::from_secs(6);
/// Longest a player is kept waiting for one missing segment.
const SEGMENT_WAIT: Duration = Duration::from_secs(30 * 60);
const SUBTITLE_EXTENSIONS: &[&str] = &["vtt", "srt", "webvtt", "ttml", "dfxp", "ass", "ssa"];

/// What a probe learns about one segment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SegmentInfo {
    pub duration: f64,
    pub has_video: bool,
    pub has_audio: bool,
}

/// Reads one playable chunk (init + segment for fMP4). `None` means the chunk
/// cannot be played as is (still encrypted, damaged, or not media).
pub type Probe = Arc<dyn Fn(&Path) -> Option<SegmentInfo> + Send + Sync>;

/// A stream folder written by N_m3u8DL-RE.
#[derive(Debug, Clone, PartialEq)]
pub struct StreamDir {
    pub path: PathBuf,
    pub init: Option<PathBuf>,
    /// Finished segments by index.
    pub segments: BTreeMap<u64, PathBuf>,
    /// Lowest index seen, finished or still being written.
    pub first_index: Option<u64>,
}

impl StreamDir {
    /// Finished segments that follow each other from the first one.
    pub fn contiguous(&self) -> Vec<(u64, PathBuf)> {
        let mut out = Vec::new();
        let Some(mut next) = self.first_index else {
            return out;
        };
        while let Some(path) = self.segments.get(&next) {
            out.push((next, path.clone()));
            next += 1;
        }
        out
    }
}

fn segment_index(name: &str) -> Option<(u64, bool)> {
    // "00012.ts" finished; "00012.ts.tmp" / "00012.ts.downloading" in progress.
    let (stem, rest) = name.split_once('.')?;
    if stem.is_empty() || !stem.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let index = stem.parse().ok()?;
    let mut parts = rest.split('.');
    let extension = parts.next()?.to_ascii_lowercase();
    if extension.is_empty() || SUBTITLE_EXTENSIONS.contains(&extension.as_str()) {
        return None;
    }
    match parts.next() {
        None => Some((index, true)),
        Some(_) => Some((index, false)),
    }
}

/// Finds the stream folders under an N_m3u8DL-RE workspace.
pub fn discover(workspace: &Path) -> Vec<StreamDir> {
    let mut found = Vec::new();
    walk(workspace, 0, &mut found);
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found
}

fn walk(dir: &Path, depth: usize, found: &mut Vec<StreamDir>) {
    if depth > 3 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut stream = StreamDir {
        path: dir.to_path_buf(),
        init: None,
        segments: BTreeMap::new(),
        first_index: None,
    };
    let mut decrypted_init = None;
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if kind.is_dir() {
            walk(&path, depth + 1, found);
            continue;
        }
        if !kind.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()).map(str::to_owned) else {
            continue;
        };
        if name.starts_with("_init") && !name.ends_with(".tmp") {
            if name.contains("_dec") {
                decrypted_init = Some(path);
            } else {
                stream.init.get_or_insert(path);
            }
            continue;
        }
        if let Some((index, finished)) = segment_index(&name) {
            stream.first_index = Some(stream.first_index.map_or(index, |v| v.min(index)));
            if finished && entry.metadata().is_ok_and(|m| m.len() > 0) {
                stream.segments.insert(index, path);
            }
        }
    }
    if decrypted_init.is_some() {
        stream.init = decrypted_init;
    }
    if stream.first_index.is_some() {
        found.push(stream);
    }
}

/// True when the workspace already holds the first finished segment of a stream.
pub fn available(workspace: &Path) -> bool {
    discover(workspace)
        .iter()
        .any(|stream| !stream.contiguous().is_empty())
}

#[derive(Debug, Clone)]
struct CachedSegment {
    file: String,
    duration: f64,
}

#[derive(Debug, Default)]
struct CachedStream {
    /// Source folder name, to keep matching the same stream on every refresh.
    source: String,
    init: Option<String>,
    segments: Vec<CachedSegment>,
    next_index: Option<u64>,
    has_video: bool,
    has_audio: bool,
    /// The first segment could not be played (for example DRM).
    unplayable: bool,
    /// Linked from the workspace but not probed yet: (index, cached path).
    pending: Vec<(u64, PathBuf)>,
    /// Every finished segment, also those after a gap: index → cached name.
    linked: BTreeMap<u64, String>,
    /// The engine's complete list, when it is known.
    plan: Option<Vec<PlannedSegment>>,
}

/// One segment of the engine's `meta_selected.json`.
#[derive(Debug, Clone, PartialEq)]
struct PlannedSegment {
    index: u64,
    duration: f64,
    /// First segment of a part after the first one.
    discontinuity: bool,
}

/// The engine's list for one stream folder. Folders are named
/// `{position}_{group}_{codecs}_{bandwidth}_{language}`.
fn planned_segments(folder: &Path) -> Option<Vec<PlannedSegment>> {
    let name = folder.file_name()?.to_str()?;
    let position: usize = name.split('_').next()?.parse().ok()?;
    let streams = selected_streams(folder.parent()?)?;
    let stream = streams.get(position)?;
    if let Some(bandwidth) = stream.get("Bandwidth").and_then(|v| v.as_u64()) {
        if !name.contains(&format!("_{bandwidth}_")) {
            return None;
        }
    }
    let playlist = stream.get("Playlist")?;
    if playlist.get("IsLive")?.as_bool()? {
        return None;
    }
    let mut plan: Vec<PlannedSegment> = Vec::new();
    for part in playlist.get("MediaParts")?.as_array()? {
        for (offset, segment) in part.get("MediaSegments")?.as_array()?.iter().enumerate() {
            let index = segment.get("Index")?.as_u64()?;
            if plan.last().is_some_and(|last| last.index >= index) {
                return None;
            }
            let duration = segment.get("Duration")?.as_f64()?;
            if !(duration.is_finite() && duration > 0.0) {
                return None;
            }
            plan.push(PlannedSegment {
                index,
                duration,
                discontinuity: offset == 0 && !plan.is_empty(),
            });
        }
    }
    (!plan.is_empty()).then_some(plan)
}

fn selected_streams(folder: &Path) -> Option<Vec<serde_json::Value>> {
    let bytes = fs::read(folder.join("meta_selected.json")).ok()?;
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    serde_json::from_slice(bytes).ok()
}

/// How many video and audio streams the engine is downloading, if known.
fn expected_streams(workspace: &Path) -> Option<usize> {
    let folder = discover(workspace).first()?.path.parent()?.to_path_buf();
    Some(
        selected_streams(&folder)?
            .iter()
            .filter(|stream| {
                stream.get("MediaType").and_then(|kind| kind.as_str()) != Some("SUBTITLES")
            })
            .count(),
    )
}

struct SessionState {
    streams: Vec<CachedStream>,
    ended: bool,
    last_access: Instant,
}

/// Segments of one stream to probe: (stream position, init file, segments).
type ProbeWork = (usize, Option<PathBuf>, Vec<(u64, PathBuf)>);

/// One task's preview.
pub struct Session {
    pub token: String,
    workspace: PathBuf,
    cache: PathBuf,
    probe: Probe,
    state: Mutex<SessionState>,
}

fn link_or_copy(source: &Path, target: &Path) -> Result<()> {
    if target.exists() {
        return Ok(());
    }
    if fs::hard_link(source, target).is_err() {
        let temporary = target.with_extension("partial");
        fs::copy(source, &temporary)?;
        fs::rename(&temporary, target)?;
    }
    Ok(())
}

impl Session {
    pub fn new(workspace: PathBuf, cache: PathBuf, probe: Probe) -> Result<Arc<Self>> {
        fs::create_dir_all(&cache)?;
        Ok(Arc::new(Self {
            token: uuid::Uuid::new_v4().simple().to_string(),
            workspace,
            cache,
            probe,
            state: Mutex::new(SessionState {
                streams: Vec::new(),
                ended: false,
                last_access: Instant::now(),
            }),
        }))
    }

    /// Links newly finished segments into the cache. Safe to call often.
    pub fn sync(&self) -> Result<()> {
        let found = discover(&self.workspace);
        let mut state = self.state.lock().unwrap();
        for dir in found {
            let source = dir
                .path
                .strip_prefix(&self.workspace)
                .unwrap_or(&dir.path)
                .to_string_lossy()
                .into_owned();
            let position = match state.streams.iter().position(|s| s.source == source) {
                Some(position) => position,
                None => {
                    state.streams.push(CachedStream {
                        source: source.clone(),
                        ..Default::default()
                    });
                    state.streams.len() - 1
                }
            };
            let folder = self.cache.join(format!("s{position}"));
            fs::create_dir_all(&folder)?;
            let stream = &mut state.streams[position];
            if stream.init.is_none() {
                if let Some(init) = &dir.init {
                    let extension = init.extension().and_then(|e| e.to_str()).unwrap_or("mp4");
                    let name = format!("init.{extension}");
                    link_or_copy(init, &folder.join(&name))?;
                    stream.init = Some(name);
                }
            }
            if stream.plan.is_none() {
                stream.plan = planned_segments(&dir.path);
            }
            for (index, path) in &dir.segments {
                if stream.linked.contains_key(index) {
                    continue;
                }
                let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                link_or_copy(path, &folder.join(name))?;
                stream.linked.insert(*index, name.to_owned());
            }
            let start = stream.next_index.or(dir.first_index);
            let Some(mut next) = start else {
                continue;
            };
            while let Some(path) = dir.segments.get(&next) {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .context("segment name")?
                    .to_owned();
                let target = folder.join(&name);
                link_or_copy(path, &target)?;
                stream.pending.push((next, target));
                next += 1;
            }
            stream.next_index = Some(next);
        }
        Ok(())
    }

    /// Probes up to `limit` linked segments. Returns how many are still waiting.
    fn probe_pending(&self, limit: usize) -> usize {
        let work: Vec<ProbeWork> = {
            let mut state = self.state.lock().unwrap();
            let mut budget = limit;
            let mut work = Vec::new();
            for (position, stream) in state.streams.iter_mut().enumerate() {
                // The engine's list already has the durations: one probe tells
                // whether the stream plays and what it holds.
                if stream.unplayable
                    || budget == 0
                    || (stream.plan.is_some() && !stream.segments.is_empty())
                {
                    continue;
                }
                let wanted = if stream.plan.is_some() { 1 } else { budget };
                let take = stream.pending.len().min(wanted);
                if take == 0 {
                    continue;
                }
                budget -= take;
                let init = stream
                    .init
                    .as_ref()
                    .map(|name| self.cache.join(format!("s{position}")).join(name));
                work.push((position, init, stream.pending.drain(..take).collect()));
            }
            work
        };
        let mut results = Vec::new();
        for (position, init, items) in work {
            let mut probed = Vec::new();
            for (index, path) in items {
                let info = match &init {
                    Some(init) => probe_with_init(&self.probe, init, &path),
                    None => (self.probe)(&path),
                };
                probed.push((index, path, info));
            }
            results.push((position, probed));
        }
        let mut state = self.state.lock().unwrap();
        for (position, probed) in results {
            let stream = &mut state.streams[position];
            let mut stop = false;
            for (index, path, info) in probed {
                if stop {
                    stream.pending.push((index, path));
                    continue;
                }
                match info {
                    Some(info) => {
                        if stream.segments.is_empty() {
                            stream.has_video = info.has_video;
                            stream.has_audio = info.has_audio;
                        }
                        stream.segments.push(CachedSegment {
                            file: path
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_default(),
                            duration: info.duration.max(0.001),
                        });
                    }
                    None if stream.segments.is_empty() => {
                        stream.unplayable = true;
                        stop = true;
                    }
                    None => {
                        // Keep the playlist at the last good segment; try again
                        // on the next refresh.
                        stream.pending.insert(0, (index, path));
                        stop = true;
                    }
                }
            }
            stream.pending.sort_by_key(|(index, _)| *index);
        }
        state
            .streams
            .iter()
            .filter(|s| s.plan.is_none())
            .map(|s| s.pending.len())
            .sum()
    }

    /// The download stopped: link what is left and close the playlist.
    pub fn finish(&self) {
        let _ = self.sync();
        self.state.lock().unwrap().ended = true;
    }

    /// The download was resumed after a pause: the playlist grows again.
    pub fn resume(&self) {
        self.state.lock().unwrap().ended = false;
    }

    fn touch(&self) {
        self.state.lock().unwrap().last_access = Instant::now();
    }

    fn idle(&self) -> bool {
        let state = self.state.lock().unwrap();
        let limit = if state.ended {
            IDLE_AFTER_END
        } else {
            IDLE_WHILE_RUNNING
        };
        state.last_access.elapsed() > limit
    }

    /// Prepares the first answer: at least the first segment of a playable
    /// video (or audio) stream.
    pub fn prepare(&self) -> Result<()> {
        // Players read the list of streams once: give a separate audio stream a
        // moment to deliver its first segment, or the video would stay silent.
        let deadline = Instant::now() + STREAMS_WAIT;
        loop {
            self.sync()?;
            self.probe_pending(PROBES_PER_REQUEST);
            let state = self.state.lock().unwrap();
            let started = state
                .streams
                .iter()
                .filter(|s| s.unplayable || !s.segments.is_empty())
                .count();
            let waiting =
                !state.ended && expected_streams(&self.workspace).is_some_and(|n| started < n);
            drop(state);
            if !waiting || Instant::now() >= deadline {
                break;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        let state = self.state.lock().unwrap();
        if state
            .streams
            .iter()
            .any(|s| !s.unplayable && !s.segments.is_empty())
        {
            Ok(())
        } else if state.streams.iter().any(|s| s.unplayable) {
            bail!("hls_preview_not_playable")
        } else {
            bail!("hls_preview_no_segment_yet")
        }
    }

    fn refresh(&self) -> bool {
        let ended = self.state.lock().unwrap().ended;
        if !ended {
            let _ = self.sync();
        }
        self.probe_pending(PROBES_PER_REQUEST) == 0 && ended
    }

    /// The URL path players open.
    pub fn entry_path(&self) -> String {
        format!("/{}/index.m3u8", self.token)
    }

    fn playable(state: &SessionState) -> (Option<usize>, Option<usize>) {
        let usable = |s: &CachedStream| !s.unplayable && !s.segments.is_empty();
        let video = state.streams.iter().position(|s| usable(s) && s.has_video);
        let audio = state
            .streams
            .iter()
            .position(|s| usable(s) && !s.has_video && s.has_audio);
        (video, audio)
    }

    /// `index.m3u8`: the video playlist, or a master playlist pairing video
    /// with a separate audio stream.
    pub fn index(&self) -> Option<String> {
        let complete = self.refresh();
        let state = self.state.lock().unwrap();
        match Self::playable(&state) {
            (Some(video), Some(audio)) => Some(format!(
                "#EXTM3U\n#EXT-X-VERSION:6\n#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"audio\",NAME=\"audio\",DEFAULT=YES,AUTOSELECT=YES,URI=\"s{audio}.m3u8\"\n#EXT-X-STREAM-INF:BANDWIDTH=2000000,AUDIO=\"audio\"\ns{video}.m3u8\n"
            )),
            (Some(only), None) | (None, Some(only)) => {
                Some(render_stream(&state, only, complete))
            }
            (None, None) => None,
        }
    }

    pub fn media(&self, position: usize) -> Option<String> {
        let complete = self.refresh();
        let state = self.state.lock().unwrap();
        let stream = state.streams.get(position)?;
        (!stream.unplayable && !stream.segments.is_empty())
            .then(|| render_stream(&state, position, complete))
    }

    fn file(&self, position: usize, name: &str) -> Option<PathBuf> {
        let state = self.state.lock().unwrap();
        let stream = state.streams.get(position)?;
        let known =
            stream.init.as_deref() == Some(name) || stream.linked.values().any(|file| file == name);
        known.then(|| self.cache.join(format!("s{position}")).join(name))
    }

    /// A planned segment by index (`n12.ts`). `Err(true)` means it may still come.
    fn planned_file(&self, position: usize, name: &str) -> std::result::Result<PathBuf, bool> {
        let index: u64 = name
            .strip_prefix('n')
            .and_then(|rest| rest.split('.').next())
            .and_then(|digits| digits.parse().ok())
            .ok_or(false)?;
        let find = || {
            let state = self.state.lock().unwrap();
            let stream = state.streams.get(position)?;
            let file = stream.linked.get(&index)?;
            Some(self.cache.join(format!("s{position}")).join(file))
        };
        if let Some(file) = find() {
            return Ok(file);
        }
        let planned = self
            .state
            .lock()
            .unwrap()
            .streams
            .get(position)
            .and_then(|stream| stream.plan.as_ref())
            .is_some_and(|plan| plan.iter().any(|segment| segment.index == index));
        if !planned {
            return Err(false);
        }
        let _ = self.sync();
        // While the workspace exists the download may go on, even after a pause.
        find().ok_or_else(|| self.workspace.is_dir())
    }
}

fn probe_with_init(probe: &Probe, init: &Path, segment: &Path) -> Option<SegmentInfo> {
    let joined = segment.with_extension("probe.mp4");
    let mut bytes = fs::read(init).ok()?;
    bytes.extend(fs::read(segment).ok()?);
    fs::write(&joined, bytes).ok()?;
    let info = probe(&joined);
    let _ = fs::remove_file(&joined);
    info
}

fn render_stream(state: &SessionState, position: usize, complete: bool) -> String {
    let stream = &state.streams[position];
    match &stream.plan {
        Some(plan) => render_plan(stream, plan, position, state.ended),
        None => render_media(stream, position, complete),
    }
}

/// The whole video as a finished playlist. When the download is stopped, only
/// the segments at hand, so the player ends instead of waiting for nothing.
fn render_plan(
    stream: &CachedStream,
    plan: &[PlannedSegment],
    position: usize,
    stopped: bool,
) -> String {
    let shown: Vec<&PlannedSegment> = plan
        .iter()
        .take_while(|segment| !stopped || stream.linked.contains_key(&segment.index))
        .collect();
    let target = shown
        .iter()
        .map(|segment| segment.duration.ceil() as u64)
        .max()
        .unwrap_or(1)
        .max(1);
    let extension = stream
        .segments
        .first()
        .and_then(|segment| segment.file.rsplit_once('.'))
        .map_or("ts", |(_, extension)| extension);
    let mut out = format!(
        "#EXTM3U\n#EXT-X-VERSION:{}\n#EXT-X-TARGETDURATION:{target}\n#EXT-X-MEDIA-SEQUENCE:0\n#EXT-X-PLAYLIST-TYPE:VOD\n",
        if stream.init.is_some() { 7 } else { 3 }
    );
    if let Some(init) = &stream.init {
        out.push_str(&format!("#EXT-X-MAP:URI=\"s{position}/{init}\"\n"));
    }
    for segment in shown {
        if segment.discontinuity {
            out.push_str("#EXT-X-DISCONTINUITY\n");
        }
        out.push_str(&format!(
            "#EXTINF:{:.3},\ns{position}/n{}.{extension}\n",
            segment.duration, segment.index
        ));
    }
    out.push_str("#EXT-X-ENDLIST\n");
    out
}

/// Renders one media playlist. EVENT playlists only grow, which lets players
/// keep refreshing until `#EXT-X-ENDLIST`.
fn render_media(stream: &CachedStream, position: usize, complete: bool) -> String {
    let target = stream
        .segments
        .iter()
        .map(|s| s.duration.ceil() as u64)
        .max()
        .unwrap_or(1)
        .max(1);
    let mut out = format!(
        "#EXTM3U\n#EXT-X-VERSION:{}\n#EXT-X-TARGETDURATION:{target}\n#EXT-X-MEDIA-SEQUENCE:0\n#EXT-X-PLAYLIST-TYPE:EVENT\n",
        if stream.init.is_some() { 7 } else { 3 }
    );
    if let Some(init) = &stream.init {
        out.push_str(&format!("#EXT-X-MAP:URI=\"s{position}/{init}\"\n"));
    }
    for segment in &stream.segments {
        out.push_str(&format!(
            "#EXTINF:{:.3},\ns{position}/{}\n",
            segment.duration, segment.file
        ));
    }
    if complete {
        out.push_str("#EXT-X-ENDLIST\n");
    }
    out
}

/// Probes with ffprobe: duration and which kinds of streams the chunk holds.
pub fn ffprobe(executable: PathBuf) -> Probe {
    Arc::new(move |path: &Path| {
        let mut command = std::process::Command::new(&executable);
        command.args([
            "-v",
            "error",
            "-show_entries",
            "format=duration:stream=codec_type",
            "-of",
            "json",
        ]);
        command.arg(path);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        let output = command.output().ok()?;
        if !output.status.success() {
            return None;
        }
        parse_ffprobe(&output.stdout)
    })
}

fn parse_ffprobe(json: &[u8]) -> Option<SegmentInfo> {
    let value: serde_json::Value = serde_json::from_slice(json).ok()?;
    let duration = value
        .pointer("/format/duration")?
        .as_str()?
        .parse::<f64>()
        .ok()
        .filter(|d| d.is_finite() && *d > 0.0)?;
    let kinds: Vec<&str> = value
        .get("streams")?
        .as_array()?
        .iter()
        .filter_map(|s| s.get("codec_type")?.as_str())
        .collect();
    let has_video = kinds.contains(&"video");
    let has_audio = kinds.contains(&"audio");
    (has_video || has_audio).then_some(SegmentInfo {
        duration,
        has_video,
        has_audio,
    })
}

struct FileEntry {
    task: String,
    extension: String,
    source: FileSource,
    last_access: Instant,
}

/// Local server shared by every preview session.
pub struct Server {
    port: u16,
    files: Mutex<HashMap<String, FileEntry>>,
    sessions: Mutex<HashMap<String, Arc<Session>>>,
    by_task: Mutex<HashMap<String, String>>,
}

static SERVER: OnceLock<Arc<Server>> = OnceLock::new();
static STARTING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

impl Server {
    /// Starts the server on first use.
    pub async fn get() -> Result<Arc<Server>> {
        if let Some(server) = SERVER.get() {
            return Ok(server.clone());
        }
        let _guard = STARTING.lock().await;
        if let Some(server) = SERVER.get() {
            return Ok(server.clone());
        }
        let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
        let server = Arc::new(Server {
            port: listener.local_addr()?.port(),
            files: Mutex::new(HashMap::new()),
            sessions: Mutex::new(HashMap::new()),
            by_task: Mutex::new(HashMap::new()),
        });
        let accept = server.clone();
        tokio::spawn(async move {
            loop {
                let Ok((stream, peer)) = listener.accept().await else {
                    continue;
                };
                if !peer.ip().is_loopback() {
                    continue;
                }
                let server = accept.clone();
                tokio::spawn(async move {
                    let _ = server.handle(stream).await;
                });
            }
        });
        let janitor = server.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(60)).await;
                janitor.collect_idle();
            }
        });
        let _ = SERVER.set(server.clone());
        Ok(server)
    }

    pub fn running() -> Option<Arc<Server>> {
        SERVER.get().cloned()
    }

    /// The session of a task, made on first use. Returns the URL to open.
    pub async fn open(
        self: &Arc<Self>,
        task: &str,
        workspace: PathBuf,
        cache: PathBuf,
        probe: Probe,
    ) -> Result<String> {
        let existing = {
            let by_task = self.by_task.lock().unwrap();
            by_task
                .get(task)
                .and_then(|token| self.sessions.lock().unwrap().get(token).cloned())
        };
        let session = match existing {
            Some(session) => session,
            None => {
                let session = Session::new(workspace, cache, probe)?;
                self.sessions
                    .lock()
                    .unwrap()
                    .insert(session.token.clone(), session.clone());
                self.by_task
                    .lock()
                    .unwrap()
                    .insert(task.to_owned(), session.token.clone());
                session
            }
        };
        let prepared = session.clone();
        let result = tokio::task::spawn_blocking(move || prepared.prepare()).await?;
        if let Err(error) = result {
            self.remove(task);
            return Err(error);
        }
        session.touch();
        Ok(format!(
            "http://127.0.0.1:{}{}",
            self.port,
            session.entry_path()
        ))
    }

    /// Serves a single file (MP4 and similar) that is still being filled in.
    /// Returns the URL to open.
    pub async fn open_file(
        &self,
        task: &str,
        extension: &str,
        source: FileSource,
    ) -> Result<String> {
        let probe = source.clone();
        let name = extension.to_owned();
        tokio::task::spawn_blocking(move || {
            let view = probe().context("hls_preview_no_segment_yet")?;
            file_preview::check_start(&view, &name)
        })
        .await??;
        let mut files = self.files.lock().unwrap();
        files.retain(|_, entry| entry.last_access.elapsed() < IDLE_WHILE_RUNNING);
        let token = match files.iter().find(|(_, entry)| entry.task == task) {
            Some((token, _)) => token.clone(),
            None => uuid::Uuid::new_v4().simple().to_string(),
        };
        files.insert(
            token.clone(),
            FileEntry {
                task: task.to_owned(),
                extension: extension.to_owned(),
                source,
                last_access: Instant::now(),
            },
        );
        Ok(format!(
            "http://127.0.0.1:{}/{token}/video.{extension}",
            self.port
        ))
    }

    fn file_source(&self, path: &str) -> Option<(FileSource, String)> {
        let (token, _) = path.trim_start_matches('/').split_once('/')?;
        let mut files = self.files.lock().unwrap();
        let entry = files.get_mut(token)?;
        entry.last_access = Instant::now();
        Some((entry.source.clone(), entry.extension.clone()))
    }

    /// Called when the task's engine stops, before its workspace is removed.
    pub fn finish(&self, task: &str) {
        let token = self.by_task.lock().unwrap().get(task).cloned();
        if let Some(session) = token.and_then(|t| self.sessions.lock().unwrap().get(&t).cloned()) {
            session.finish();
        }
    }

    /// Called when the task's engine starts. A pause closed the playlist, and a
    /// preview opened after resuming must follow the download again.
    pub fn resume(&self, task: &str) {
        let token = self.by_task.lock().unwrap().get(task).cloned();
        if let Some(session) = token.and_then(|t| self.sessions.lock().unwrap().get(&t).cloned()) {
            session.resume();
        }
    }

    pub fn has_session(&self, task: &str) -> bool {
        self.by_task.lock().unwrap().contains_key(task)
    }

    fn remove(&self, task: &str) {
        if let Some(token) = self.by_task.lock().unwrap().remove(task) {
            if let Some(session) = self.sessions.lock().unwrap().remove(&token) {
                let _ = fs::remove_dir_all(&session.cache);
            }
        }
    }

    fn collect_idle(&self) {
        let idle: Vec<String> = self
            .by_task
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, token)| {
                self.sessions
                    .lock()
                    .unwrap()
                    .get(*token)
                    .is_none_or(|s| s.idle())
            })
            .map(|(task, _)| task.clone())
            .collect();
        for task in idle {
            self.remove(&task);
        }
    }

    async fn handle(&self, mut stream: TcpStream) -> Result<()> {
        let mut request = Vec::new();
        let mut buffer = [0u8; 2048];
        while !request.windows(4).any(|w| w == b"\r\n\r\n") {
            let read =
                tokio::time::timeout(Duration::from_secs(10), stream.read(&mut buffer)).await??;
            if read == 0 || request.len() > 16 * 1024 {
                return Ok(());
            }
            request.extend_from_slice(&buffer[..read]);
        }
        let head = String::from_utf8_lossy(&request);
        let mut parts = head.lines().next().unwrap_or_default().split_whitespace();
        let method = parts.next().unwrap_or_default().to_owned();
        let target = parts.next().unwrap_or_default().to_owned();
        let path = target.split('?').next().unwrap_or_default();
        if method == "GET" || method == "HEAD" {
            if let Some((source, extension)) = self.file_source(path) {
                let range = head.lines().skip(1).find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.eq_ignore_ascii_case("range")
                        .then(|| value.trim().to_owned())
                });
                return file_preview::serve(
                    stream,
                    source,
                    &extension,
                    range.as_deref(),
                    method == "HEAD",
                )
                .await;
            }
        }
        let response = if method == "GET" || method == "HEAD" {
            let mut ignored = [0u8; 64];
            tokio::select! {
                response = self.route(path) => response,
                // The player seeked or closed while a segment was awaited.
                _ = stream.read(&mut ignored) => return Ok(()),
            }
        } else {
            None
        };
        let head_only = method == "HEAD";
        match response {
            Some((content_type, body)) => {
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                stream.write_all(header.as_bytes()).await?;
                if !head_only {
                    stream.write_all(&body).await?;
                }
            }
            None => {
                stream
                    .write_all(
                        b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                    )
                    .await?;
            }
        }
        stream.shutdown().await.ok();
        Ok(())
    }

    async fn route(&self, path: &str) -> Option<(&'static str, Vec<u8>)> {
        let mut pieces = path.trim_start_matches('/').splitn(3, '/');
        let token = pieces.next()?;
        let session = self.sessions.lock().unwrap().get(token).cloned()?;
        session.touch();
        let first = pieces.next()?.to_owned();
        let second = pieces.next().map(str::to_owned);
        const PLAYLIST: &str = "application/vnd.apple.mpegurl";
        match second {
            None if first == "index.m3u8" => {
                let session = session.clone();
                let body = tokio::task::spawn_blocking(move || session.index())
                    .await
                    .ok()??;
                Some((PLAYLIST, body.into_bytes()))
            }
            None => {
                let position = first
                    .strip_prefix('s')?
                    .strip_suffix(".m3u8")?
                    .parse::<usize>()
                    .ok()?;
                let session = session.clone();
                let body = tokio::task::spawn_blocking(move || session.media(position))
                    .await
                    .ok()??;
                Some((PLAYLIST, body.into_bytes()))
            }
            Some(name) => {
                let position = first.strip_prefix('s')?.parse::<usize>().ok()?;
                if name.contains(['/', '\\']) || name.starts_with('.') {
                    return None;
                }
                let since = Instant::now();
                let file = loop {
                    if let Some(file) = session.file(position, &name) {
                        break file;
                    }
                    let (lookup, wanted) = (session.clone(), name.clone());
                    match tokio::task::spawn_blocking(move || {
                        lookup.planned_file(position, &wanted)
                    })
                    .await
                    .ok()?
                    {
                        Ok(file) => break file,
                        Err(true) if since.elapsed() < SEGMENT_WAIT => {
                            session.touch();
                            tokio::time::sleep(Duration::from_millis(400)).await;
                        }
                        Err(_) => return None,
                    }
                };
                let content_type = match Path::new(&name)
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(str::to_ascii_lowercase)
                    .as_deref()
                {
                    Some("ts") => "video/mp2t",
                    Some("aac") => "audio/aac",
                    Some("mp3") => "audio/mpeg",
                    _ => "video/mp4",
                };
                let body = tokio::fs::read(file).await.ok()?;
                Some((content_type, body))
            }
        }
    }
}

/// Removes caches left by an earlier run.
pub fn remove_stale_caches(root: &Path) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        if entry
            .file_name()
            .to_str()
            .is_some_and(|name| name.ends_with("-preview"))
        {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_probe() -> Probe {
        Arc::new(|path: &Path| {
            let text = fs::read_to_string(path).ok()?;
            if text.contains("bad") {
                return None;
            }
            Some(SegmentInfo {
                duration: if text.contains("long") { 6.5 } else { 4.0 },
                has_video: text.contains("video"),
                has_audio: text.contains("audio"),
            })
        })
    }

    fn write(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    #[test]
    fn segment_names_are_recognised() {
        assert_eq!(segment_index("00012.ts"), Some((12, true)));
        assert_eq!(segment_index("00012.ts.tmp"), Some((12, false)));
        assert_eq!(segment_index("3.m4s.downloading"), Some((3, false)));
        assert_eq!(segment_index("00001.vtt"), None);
        assert_eq!(segment_index("_init.mp4"), None);
        assert_eq!(segment_index("apocalipse-media.mp4"), None);
    }

    #[test]
    fn only_finished_segments_in_a_row_from_the_first_are_playable() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("apocalipse-media/0__avc1_1000_");
        write(&dir.join("000.ts"), "video audio");
        write(&dir.join("001.ts.tmp"), "");
        write(&dir.join("002.ts"), "video audio");
        let streams = discover(root.path());
        assert_eq!(streams.len(), 1);
        assert_eq!(streams[0].contiguous().len(), 1);
        // The first segment still downloading: nothing to play yet.
        let other = tempfile::tempdir().unwrap();
        write(&other.path().join("s/000.ts.tmp"), "");
        write(&other.path().join("s/001.ts"), "video");
        assert!(!available(other.path()));
    }

    #[test]
    fn the_playlist_grows_and_closes_when_the_download_ends() {
        let root = tempfile::tempdir().unwrap();
        let work = root.path().join("work");
        let dir = work.join("apocalipse-media/0__avc1_1000_");
        write(&dir.join("000.ts"), "video audio");
        write(&dir.join("001.ts"), "video audio long");
        write(&dir.join("002.ts.tmp"), "");
        let session = Session::new(work.clone(), root.path().join("cache"), fake_probe()).unwrap();
        session.prepare().unwrap();
        let first = session.index().unwrap();
        assert!(first.contains("#EXT-X-PLAYLIST-TYPE:EVENT"), "{first}");
        assert!(first.contains("#EXTINF:4.000,\ns0/000.ts"), "{first}");
        assert!(first.contains("#EXTINF:6.500,\ns0/001.ts"), "{first}");
        assert!(first.contains("#EXT-X-TARGETDURATION:7"), "{first}");
        assert!(!first.contains("002.ts"), "{first}");
        assert!(!first.contains("ENDLIST"), "{first}");

        fs::remove_file(dir.join("002.ts.tmp")).unwrap();
        write(&dir.join("002.ts"), "video audio");
        // The engine deletes its folder after muxing: the cache keeps playing.
        session.finish();
        fs::remove_dir_all(&work).unwrap();
        let last = session.index().unwrap();
        assert!(last.contains("s0/002.ts"), "{last}");
        assert!(last.trim_end().ends_with("#EXT-X-ENDLIST"), "{last}");
        let served = session.file(0, "000.ts").unwrap();
        assert_eq!(fs::read_to_string(served).unwrap(), "video audio");
        assert!(session.file(0, "../secret").is_none());
    }

    #[test]
    fn a_preview_follows_the_download_again_after_a_pause() {
        let root = tempfile::tempdir().unwrap();
        let work = root.path().join("work");
        write(&work.join("m/0_v/0.ts"), "video audio");
        let session = Session::new(work.clone(), root.path().join("cache"), fake_probe()).unwrap();
        session.prepare().unwrap();
        session.finish();
        assert!(session.index().unwrap().contains("ENDLIST"));
        write(&work.join("m/0_v/1.ts"), "video audio");
        session.resume();
        let index = session.index().unwrap();
        assert!(index.contains("s0/1.ts"), "{index}");
        assert!(!index.contains("ENDLIST"), "{index}");
    }

    fn plan(counts: &[(&str, usize)]) -> String {
        let streams: Vec<_> = counts
            .iter()
            .map(|(kind, count)| {
                let segments: Vec<_> = (0..*count)
                    .map(|index| serde_json::json!({"Index": index, "Duration": 4.5}))
                    .collect();
                serde_json::json!({"MediaType": kind, "Bandwidth": 1000, "Playlist": {
                    "IsLive": false, "MediaParts": [{"MediaSegments": segments}]}})
            })
            .collect();
        format!("\u{feff}{}", serde_json::Value::from(streams))
    }

    #[test]
    fn a_known_list_is_offered_whole_and_only_what_exists_after_a_pause() {
        let root = tempfile::tempdir().unwrap();
        let work = root.path().join("work");
        let folder = work.join("m/0_0_avc1_1000_");
        write(&work.join("m/meta_selected.json"), &plan(&[("VIDEO", 4)]));
        write(&folder.join("0.ts"), "video audio");
        write(&folder.join("2.ts"), "video audio");
        let session = Session::new(work.clone(), root.path().join("cache"), fake_probe()).unwrap();
        session.prepare().unwrap();
        let whole = session.index().unwrap();
        assert!(whole.contains("PLAYLIST-TYPE:VOD"), "{whole}");
        assert!(
            whole.contains("#EXTINF:4.500,\ns0/n3.ts\n#EXT-X-ENDLIST"),
            "{whole}"
        );
        assert!(session.planned_file(0, "n2.ts").is_ok());
        assert_eq!(session.planned_file(0, "n1.ts"), Err(true));
        assert_eq!(session.planned_file(0, "n9.ts"), Err(false));
        // Paused: the player gets the first segments and an end.
        session.finish();
        let paused = session.index().unwrap();
        assert!(paused.contains("n0.ts") && !paused.contains("n1.ts"));
        assert!(paused.ends_with("#EXT-X-ENDLIST\n"), "{paused}");
        session.resume();
        write(&folder.join("1.ts"), "video audio");
        assert!(session.planned_file(0, "n1.ts").is_ok());
        assert!(session.index().unwrap().contains("n3.ts"));
        fs::remove_dir_all(&work).unwrap();
        assert_eq!(session.planned_file(0, "n3.ts"), Err(false));
    }

    #[test]
    fn a_live_or_unrelated_list_is_not_used() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("m/0_0_avc1_1000_");
        write(&folder.join("0.ts"), "video");
        let meta = root.path().join("m/meta_selected.json");
        assert!(planned_segments(&folder).is_none());
        write(&meta, &plan(&[("VIDEO", 2)]).replace("false", "true"));
        assert!(planned_segments(&folder).is_none());
        write(&meta, &plan(&[("VIDEO", 2)]).replace("1000", "9"));
        assert!(planned_segments(&folder).is_none());
        write(&meta, &plan(&[("VIDEO", 2)]));
        assert_eq!(planned_segments(&folder).unwrap().len(), 2);
    }

    #[test]
    fn separate_audio_gets_a_master_playlist_and_fmp4_uses_its_init() {
        let root = tempfile::tempdir().unwrap();
        let work = root.path().join("work");
        write(&work.join("m/0_v/_init.mp4"), "");
        write(&work.join("m/0_v/0.m4s"), "video");
        write(&work.join("m/1_a/_init.mp4"), "");
        write(&work.join("m/1_a/0.m4s"), "audio");
        let session = Session::new(work, root.path().join("cache"), fake_probe()).unwrap();
        session.prepare().unwrap();
        let index = session.index().unwrap();
        assert!(index.contains("#EXT-X-MEDIA:TYPE=AUDIO"), "{index}");
        assert!(index.contains("URI=\"s1.m3u8\""), "{index}");
        assert!(index.contains("\ns0.m3u8"), "{index}");
        let video = session.media(0).unwrap();
        assert!(video.contains("#EXT-X-MAP:URI=\"s0/init.mp4\""), "{video}");
        assert!(video.contains("s0/0.m4s"), "{video}");
    }

    #[test]
    fn a_stream_that_cannot_be_played_is_reported() {
        let root = tempfile::tempdir().unwrap();
        let work = root.path().join("work");
        write(&work.join("m/0_v/000.ts"), "bad");
        let session = Session::new(work, root.path().join("cache"), fake_probe()).unwrap();
        let error = session.prepare().unwrap_err().to_string();
        assert_eq!(error, "hls_preview_not_playable");
    }

    #[test]
    fn ffprobe_output_is_read() {
        let json = br#"{"streams":[{"codec_type":"video"},{"codec_type":"audio"}],"format":{"duration":"4.004000"}}"#;
        assert_eq!(
            parse_ffprobe(json),
            Some(SegmentInfo {
                duration: 4.004,
                has_video: true,
                has_audio: true
            })
        );
        assert_eq!(parse_ffprobe(br#"{"streams":[],"format":{}}"#), None);
    }
}
