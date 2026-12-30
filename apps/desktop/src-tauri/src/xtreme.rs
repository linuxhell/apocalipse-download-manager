use base64::Engine as _;
use reqwest::Client;
use serde_json::{json, Map, Value};
use std::{
    collections::HashMap,
    fs,
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::Duration,
};

#[derive(Clone)]
pub struct Endpoint {
    base_url: String,
    secret: String,
    client: Client,
}

pub struct Runtime {
    child: Child,
    endpoint: Endpoint,
    port: u16,
}

#[derive(Clone, Default)]
pub struct RequestContext {
    pub ssh_host_key: Option<String>,
    pub ssh_identity: Option<String>,
    pub method: String,
    pub headers: HashMap<String, String>,
    pub body: String,
    /// Native transfer HTTP/HTTPS/FTP proxy URI.
    pub proxy_url: Option<String>,
    pub proxy_username: Option<String>,
    pub proxy_password: Option<String>,
    pub proxy_required: bool,
}

#[derive(Debug, Clone, Default)]
pub struct RuntimeStatus {
    pub diagnostics: Option<Value>,
    pub status: String,
    pub downloaded: u64,
    pub total: u64,
    pub upload_speed: u64,
    pub speed: u64,
    pub connections: u64,
    pub error_message: Option<String>,
    // BitTorrent-only: populated when tellStatus includes a "bittorrent"
    // object, absent for plain HTTP/FTP transfers.
    pub seeders: Option<u64>,
    // Number of HTTP/HTTPS webseed URIs xtreme is actively pulling from
    // alongside the BT swarm for this download (0 for a plain HTTP/FTP
    // task, where every file only ever has its own source URI "in use").
    pub web_seeds: u64,
    /// Sum of xtreme-reported lengths for selected torrent files.
    pub selected_file_bytes: u64,
}

fn number(value: Option<&Value>) -> u64 {
    value
        .and_then(|value| {
            value
                .as_str()
                .and_then(|text| text.parse::<u64>().ok())
                .or_else(|| value.as_u64())
        })
        .unwrap_or(0)
}

fn reserve_loopback_port(requested: Option<u16>) -> Result<u16, String> {
    if let Some(port) = requested.filter(|port| *port > 0) {
        let listener = TcpListener::bind(("127.0.0.1", port)).map_err(|error| error.to_string())?;
        drop(listener);
        return Ok(port);
    }
    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|error| error.to_string())?;
    let port = listener
        .local_addr()
        .map_err(|error| error.to_string())?
        .port();
    drop(listener);
    Ok(port)
}

impl Runtime {
    pub fn spawn(
        executable: &Path,
        runtime_root: &Path,
        requested_port: Option<u16>,
        secret: &str,
    ) -> Result<Self, String> {
        if !executable.is_file() {
            return Err("xtreme_not_found".to_owned());
        }
        fs::create_dir_all(runtime_root).map_err(|e| e.to_string())?;
        let attempts = if requested_port.is_some() { 1 } else { 4 };
        let mut last = String::new();
        for attempt in 0..attempts {
            match Self::spawn_once(executable, runtime_root, requested_port, secret) {
                Ok(r) => return Ok(r),
                Err(e) => {
                    last = e;
                    if attempt + 1 < attempts {
                        std::thread::sleep(Duration::from_millis(50));
                    }
                }
            }
        }
        Err(last)
    }

    fn spawn_once(
        executable: &Path,
        runtime_root: &Path,
        requested_port: Option<u16>,
        secret: &str,
    ) -> Result<Self, String> {
        let port = reserve_loopback_port(requested_port)?;
        let session = runtime_root.join("xtreme-session.json");
        let log = runtime_root.join("xtreme.log");
        let mut command = Command::new(executable);
        command.current_dir(runtime_root);
        command
            .arg("serve")
            .arg("--port")
            .arg(port.to_string())
            .arg("--secret")
            .arg(secret)
            .arg("--dir")
            .arg(runtime_root)
            .arg("--log")
            .arg(&log)
            .arg("--session-file")
            .arg(&session)
            .arg("--stop-with-process")
            .arg(std::process::id().to_string())
            .arg("--listen-port")
            .arg("6881-6999")
            .arg("--enable-lpd")
            .arg("--bt-max-peers")
            .arg("50")
            .arg("--seed-time-minutes")
            .arg("0")
            .arg("--seed-ratio")
            .arg("0")
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        let mut child = command.spawn().map_err(|e| e.to_string())?;
        std::thread::sleep(Duration::from_millis(150));
        if let Ok(Some(status)) = child.try_wait() {
            return Err(format!("xtreme_exited_early:{status}"));
        }
        let client = Client::builder()
            .connect_timeout(Duration::from_secs(2))
            .timeout(Duration::from_secs(15))
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self {
            child,
            endpoint: Endpoint {
                base_url: format!("http://127.0.0.1:{port}/jsonrpc"),
                secret: secret.to_owned(),
                client,
            },
            port,
        })
    }

    pub fn endpoint(&self) -> Endpoint {
        self.endpoint.clone()
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub fn terminate(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        self.terminate();
    }
}

impl Endpoint {
    async fn call(&self, method: &str, mut params: Vec<Value>) -> Result<Value, String> {
        params.insert(0, Value::String(format!("token:{}", self.secret)));
        let response = self
            .client
            .post(&self.base_url)
            .json(&json!({
                "jsonrpc": "2.0",
                "id": "apocalipse",
                "method": method,
                "params": params,
            }))
            .send()
            .await
            .map_err(|error| error.to_string())?
            .error_for_status()
            .map_err(|error| error.to_string())?;
        let payload: Value = response.json().await.map_err(|error| error.to_string())?;
        if let Some(error) = payload.get("error") {
            let code = error
                .get("code")
                .and_then(Value::as_i64)
                .unwrap_or_default();
            let message = error
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("xtreme_rpc_error");
            return Err(format!("xtreme_rpc_error:{code}:{message}"));
        }
        payload
            .get("result")
            .cloned()
            .ok_or_else(|| "xtreme_rpc_missing_result".to_owned())
    }

    pub async fn wait_ready(&self) -> Result<(), String> {
        let mut last_error = String::new();
        for _ in 0..80 {
            match self.call("nibiru.getVersion", Vec::new()).await {
                Ok(_) => return Ok(()),
                Err(error) => last_error = error,
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        Err(format!("xtreme_start_timeout:{last_error}"))
    }

    pub async fn version(&self) -> Result<String, String> {
        let value = self.call("nibiru.getVersion", Vec::new()).await?;
        Ok(value
            .get("version")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_owned())
    }

    pub async fn add_download(
        &self,
        source: &str,
        destination: &Path,
        connections: usize,
        context: &RequestContext,
        http_download: bool,
        download_limit: u64,
    ) -> Result<String, String> {
        if !context.body.is_empty()
            || (!context.method.is_empty() && !context.method.eq_ignore_ascii_case("GET"))
        {
            return Err("xtreme_request_requires_native_http".to_owned());
        }
        if context.proxy_required && context.proxy_url.is_none() {
            return Err("xtreme_proxy_scheme_unsupported".to_owned());
        }
        let directory = destination.parent().unwrap_or_else(|| Path::new("."));
        let mut options = Map::new();
        options.insert(
            "dir".into(),
            Value::String(directory.to_string_lossy().into_owned()),
        );
        options.insert("continue".into(), Value::String("true".into()));
        // Native transfers choose their validated staging and allocation strategy.
        if download_limit > 0 {
            options.insert(
                "max-download-limit".into(),
                Value::String(download_limit.to_string()),
            );
        }
        if let Some(proxy) = context.proxy_url.as_ref() {
            options.insert("all-proxy".into(), Value::String(proxy.clone()));
            if let Some(u) = context.proxy_username.as_ref().filter(|v| !v.is_empty()) {
                options.insert("all-proxy-user".into(), Value::String(u.clone()));
            }
            if let Some(p) = context.proxy_password.as_ref().filter(|v| !v.is_empty()) {
                options.insert("all-proxy-passwd".into(), Value::String(p.clone()));
            }
        }
        if http_download {
            let c = connections.clamp(1, 16);
            options.insert(
                "max-connection-per-server".into(),
                Value::String(c.to_string()),
            );
            options.insert("split".into(), Value::String(c.to_string()));
            options.insert("min-split-size".into(), Value::String("1M".into()));
        }
        let name = destination
            .file_name()
            .and_then(|v| v.to_str())
            .ok_or("invalid_destination")?;
        options.insert("out".into(), json!(name));
        if source
            .get(..7)
            .is_some_and(|s| s.eq_ignore_ascii_case("sftp://"))
        {
            options.insert(
                "ssh-host-key".into(),
                json!(context
                    .ssh_host_key
                    .as_ref()
                    .ok_or("sftp_host_key_required")?),
            );
            if let Some(key) = &context.ssh_identity {
                options.insert("ssh-identity".into(), json!(key));
            }
        }
        if !context.headers.is_empty() {
            options.insert(
                "header".into(),
                Value::Array(
                    context
                        .headers
                        .iter()
                        .map(|(n, v)| Value::String(format!("{n}: {v}")))
                        .collect(),
                ),
            );
        }
        let v = self
            .call(
                "nibiru.addUri",
                vec![json!([source]), Value::Object(options)],
            )
            .await?;
        v.as_str()
            .map(str::to_owned)
            .ok_or_else(|| "xtreme_gid_missing".to_owned())
    }

    /// Preserve the full Metalink descriptor instead of degrading it into an HTTP URL.
    pub async fn add_metalink_file(
        &self,
        descriptor: &str,
        destination: &Path,
        connections: usize,
        context: &RequestContext,
        download_limit: u64,
    ) -> Result<String, String> {
        let file = nibiru_xtreme::metalink::File::from_uri(descriptor)
            .map_err(|_| "metalink_invalid".to_owned())?
            .ok_or_else(|| "metalink_invalid".to_owned())?;
        if file.contains_private_url_state() {
            return Err("metalink_private_mirror_not_persisted".to_owned());
        }
        let version = self.call("nibiru.getVersion", vec![]).await?;
        if !version
            .get("enabledFeatures")
            .and_then(Value::as_array)
            .is_some_and(|features| features.iter().any(|feature| feature == "Metalink"))
        {
            return Err("xtreme_metalink_not_supported".to_owned());
        }
        let mut safe_context = context.clone();
        // Never copy origin authentication, cookies, or Referer onto independent mirrors.
        safe_context.headers.retain(|name, _| {
            matches!(
                name.to_ascii_lowercase().as_str(),
                "accept" | "accept-language" | "accept-encoding" | "user-agent"
            )
        });
        self.add_download(
            descriptor,
            destination,
            connections,
            &safe_context,
            true,
            download_limit,
        )
        .await
    }

    pub async fn status(&self, gid: &str) -> Result<RuntimeStatus, String> {
        let keys = json!([
            "status",
            "totalLength",
            "completedLength",
            "uploadLength",
            "downloadSpeed",
            "uploadSpeed",
            "connections",
            "errorMessage",
            "numSeeders",
            "files"
        ]);
        let v = self
            .call(
                "nibiru.tellStatus",
                vec![Value::String(gid.to_owned()), keys],
            )
            .await?;
        Ok(RuntimeStatus {
            diagnostics: v.get("diagnostics").cloned(),
            status: v
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            total: number(v.get("totalLength")),
            downloaded: number(v.get("completedLength")),
            selected_file_bytes: v
                .get("files")
                .and_then(Value::as_array)
                .map(|fs| {
                    fs.iter()
                        .filter(|f| f.get("selected").and_then(Value::as_str) == Some("true"))
                        .map(|f| number(f.get("length")))
                        .sum()
                })
                .unwrap_or(0),
            speed: number(v.get("downloadSpeed")),
            upload_speed: number(v.get("uploadSpeed")),
            connections: number(v.get("connections")),
            error_message: v
                .get("errorMessage")
                .and_then(Value::as_str)
                .filter(|x| !x.is_empty())
                .map(str::to_owned),
            seeders: v.get("numSeeders").map(|_| number(v.get("numSeeders"))),
            web_seeds: v
                .get("files")
                .and_then(Value::as_array)
                .map(|fs| {
                    fs.iter()
                        .filter_map(|f| f.get("uris"))
                        .filter_map(Value::as_array)
                        .flatten()
                        .filter(|u| {
                            u.get("status").and_then(Value::as_str) == Some("used")
                                && u.get("uri").and_then(Value::as_str).is_some_and(|x| {
                                    x.starts_with("http://") || x.starts_with("https://")
                                })
                        })
                        .count() as u64
                })
                .unwrap_or(0),
        })
    }

    /// Starts an active BitTorrent download from a validated .torrent payload.
    /// Magnet links are materialized to data/torrents before this method is called.
    pub async fn add_bittorrent(
        &self,
        torrent_bytes: &[u8],
        destination: &Path,
        only_files: &[usize],
        download_limit: u64,
    ) -> Result<String, String> {
        let torrent =
            nibiru_xtreme::bittorrent::metainfo::Torrent::from_torrent_file(torrent_bytes)
                .map_err(|error| error.to_string())?;
        let mut selected = vec![only_files.is_empty(); torrent.files.len()];
        for &index in only_files {
            if index == 0 || index > selected.len() || torrent.files[index - 1].pad {
                return Err("invalid_torrent_selection".into());
            }
            selected[index - 1] = true;
        }
        let partial = torrent
            .files
            .iter()
            .zip(&selected)
            .any(|(file, on)| !file.pad && !on);
        let name = destination
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| apocalipse_core::file_names::portable_component(name))
            .ok_or_else(|| "invalid_torrent_destination".to_owned())?;
        // `dir` is the parent; `out` is the reserved file/folder basename.
        // Older backends ignored torrent `out`, so fail before any payload write.
        let version = self.call("nibiru.getVersion", vec![]).await?;
        if !version
            .get("enabledFeatures")
            .and_then(Value::as_array)
            .is_some_and(|features| features.iter().any(|feature| feature == "BitTorrent-Out"))
        {
            return Err("xtreme_torrent_destination_update_required".into());
        }
        if partial
            && !version
                .get("enabledFeatures")
                .and_then(Value::as_array)
                .is_some_and(|features| {
                    features
                        .iter()
                        .any(|feature| feature == "BitTorrent-Selective-Storage")
                })
        {
            return Err("xtreme_torrent_selection_update_required".into());
        }
        let directory = destination
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let mut options = Map::new();
        options.insert(
            "dir".into(),
            Value::String(directory.to_string_lossy().into_owned()),
        );
        options.insert("out".into(), Value::String(name.to_owned()));
        options.insert("continue".into(), Value::String("true".into()));
        options.insert("file-allocation".into(), Value::String("none".into()));
        options.insert(
            "bt-prioritize-piece".into(),
            Value::String("head,tail".into()),
        );
        if download_limit > 0 {
            options.insert(
                "max-download-limit".into(),
                Value::String(download_limit.to_string()),
            );
        }
        if !only_files.is_empty() {
            options.insert(
                "select-file".into(),
                Value::String(
                    only_files
                        .iter()
                        .map(usize::to_string)
                        .collect::<Vec<_>>()
                        .join(","),
                ),
            );
        }
        let encoded = base64::engine::general_purpose::STANDARD.encode(torrent_bytes);
        let value = self
            .call(
                "nibiru.addTorrent",
                vec![
                    Value::String(encoded),
                    Value::Array(Vec::new()),
                    Value::Object(options),
                ],
            )
            .await?;
        value
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| "xtreme_gid_missing".to_owned())
    }

    /// Downloads only Magnet metadata and persists it as a real .torrent file.
    /// No torrent payload is started here. The saved file is later parsed by ADM
    /// and passed back to xtreme with the user's select-file indexes.
    pub async fn save_magnet_metadata(
        &self,
        magnet: &str,
        torrents_dir: &Path,
        mut on_progress: impl FnMut(u64, &str, u64, u64, u64, u64, Option<&str>, &Value),
    ) -> Result<PathBuf, String> {
        fs::create_dir_all(torrents_dir).map_err(|error| error.to_string())?;
        let mut options = Map::new();
        options.insert(
            "dir".into(),
            Value::String(torrents_dir.to_string_lossy().into_owned()),
        );
        options.insert("bt-metadata-only".into(), Value::String("true".into()));
        options.insert("bt-save-metadata".into(), Value::String("true".into()));
        options.insert("file-allocation".into(), Value::String("none".into()));

        let request_started = tokio::time::Instant::now();
        let gid = self
            .call(
                "nibiru.addUri",
                vec![json!([magnet]), Value::Object(options)],
            )
            .await?
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| "xtreme_gid_missing".to_owned())?;

        let started = tokio::time::Instant::now();
        let deadline = started + Duration::from_secs(150);
        let mut last_report = started;
        let mut last_status = String::new();
        let mut first_connection_ms = None;
        let mut first_metadata_byte_ms = None;
        let mut first_metadata_size_ms = None;
        let (mut peak_connections, mut peak_seeders, mut peak_total, mut peak_completed) =
            (0_u64, 0_u64, 0_u64, 0_u64);

        let result = loop {
            let value = self
                .call(
                    "nibiru.tellStatus",
                    vec![
                        Value::String(gid.clone()),
                        json!([
                            "status",
                            "errorMessage",
                            "connections",
                            "numSeeders",
                            "totalLength",
                            "completedLength",
                            "infoHash",
                            "downloadSpeed",
                            "errorCode"
                        ]),
                    ],
                )
                .await?;

            let status = value
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            peak_connections = peak_connections.max(number(value.get("connections")));
            peak_seeders = peak_seeders.max(number(value.get("numSeeders")));
            peak_total = peak_total.max(number(value.get("totalLength")));
            peak_completed = peak_completed.max(number(value.get("completedLength")));
            let info_hash = value
                .get("infoHash")
                .and_then(Value::as_str)
                .filter(|hash| !hash.is_empty());

            let now = tokio::time::Instant::now();
            let elapsed_ms = now.duration_since(started).as_millis() as u64;
            let connections = number(value.get("connections"));
            let completed = number(value.get("completedLength"));
            let total = number(value.get("totalLength"));
            if connections > 0 && first_connection_ms.is_none() {
                first_connection_ms = Some(elapsed_ms);
            }
            if completed > 0 && first_metadata_byte_ms.is_none() {
                first_metadata_byte_ms = Some(elapsed_ms);
            }
            if total > 0 && first_metadata_size_ms.is_none() {
                first_metadata_size_ms = Some(elapsed_ms);
            }
            if status != last_status
                || now.duration_since(last_report) >= Duration::from_secs(5)
                || status == "complete"
            {
                last_status = status.clone();
                last_report = now;
                on_progress(
                    now.duration_since(started).as_secs(),
                    &status,
                    connections,
                    number(value.get("numSeeders")),
                    total,
                    completed,
                    info_hash,
                    &json!({
                        "gid": gid,
                        "elapsedMs": elapsed_ms,
                        "addUriMs": started.duration_since(request_started).as_millis() as u64,
                        "firstConnectionMs": first_connection_ms,
                        "firstMetadataSizeMs": first_metadata_size_ms,
                        "firstMetadataByteMs": first_metadata_byte_ms,
                        "downloadSpeed": number(value.get("downloadSpeed")),
                        "errorCode": value.get("errorCode"),
                        "peakConnections": peak_connections,
                        "phase": if status == "complete" { "metadata_received_waiting_file" }
                          else if completed > 0 { "receiving_metadata" }
                          else if connections > 0 { "connected_waiting_metadata" }
                          else { "finding_or_connecting_peers" },
                        "limitation": "RPC connections do not prove metadata-capable peers; tracker/DHT/peer-protocol cause is not exposed",
                    }),
                );
            }

            if status == "complete" {
                let Some(info_hash) = info_hash else {
                    break Err(format!(
                        "torrent_metadata_saved_without_info_hash:connections={peak_connections}:seeders={peak_seeders}:total={peak_total}:completed={peak_completed}"
                    ));
                };
                let direct =
                    torrents_dir.join(format!("{}.torrent", info_hash.to_ascii_lowercase()));
                let mut saved = None;
                for _ in 0..30 {
                    if direct.is_file() {
                        saved = Some(direct.clone());
                        break;
                    }
                    saved = fs::read_dir(torrents_dir)
                        .ok()
                        .into_iter()
                        .flatten()
                        .filter_map(Result::ok)
                        .map(|entry| entry.path())
                        .find(|path| {
                            path.extension()
                                .and_then(|ext| ext.to_str())
                                .is_some_and(|ext| ext.eq_ignore_ascii_case("torrent"))
                                && path
                                    .file_stem()
                                    .and_then(|stem| stem.to_str())
                                    .is_some_and(|stem| stem.eq_ignore_ascii_case(info_hash))
                        });
                    if saved.is_some() {
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
                if let Some(saved) = saved {
                    break Ok(saved);
                }
                break Err(format!(
                    "torrent_metadata_file_missing:info_hash={info_hash}:connections={peak_connections}:seeders={peak_seeders}:total={peak_total}:completed={peak_completed}"
                ));
            }

            if matches!(status.as_str(), "error" | "removed") {
                break Err(value
                    .get("errorMessage")
                    .and_then(Value::as_str)
                    .filter(|message| !message.is_empty())
                    .unwrap_or("torrent_metadata_unavailable")
                    .to_owned());
            }
            if now >= deadline {
                break Err(format!(
                    "torrent_metadata_unavailable:status={status}:connections={peak_connections}:seeders={peak_seeders}:total={peak_total}:completed={peak_completed}"
                ));
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        };

        if result.is_err() {
            let _ = self.remove(&gid).await;
        }
        let _ = self.remove_result(&gid).await;
        result
    }

    pub async fn set_download_limit(&self, gid: &str, bytes_per_second: u64) -> Result<(), String> {
        let mut options = Map::new();
        options.insert(
            "max-download-limit".into(),
            Value::String(bytes_per_second.to_string()),
        );
        self.call(
            "nibiru.changeOption",
            vec![Value::String(gid.to_owned()), Value::Object(options)],
        )
        .await
        .map(|_| ())
    }

    pub async fn set_global_download_limit(&self, bytes_per_second: u64) -> Result<(), String> {
        let mut options = Map::new();
        options.insert(
            "max-overall-download-limit".into(),
            Value::String(bytes_per_second.to_string()),
        );
        self.call("nibiru.changeGlobalOption", vec![Value::Object(options)])
            .await
            .map(|_| ())
    }

    pub async fn pause(&self, gid: &str) -> Result<(), String> {
        self.call("nibiru.pause", vec![Value::String(gid.to_owned())])
            .await
            .map(|_| ())
    }

    pub async fn resume(&self, gid: &str) -> Result<(), String> {
        self.call("nibiru.resume", vec![Value::String(gid.to_owned())])
            .await
            .map(|_| ())
    }

    pub async fn remove(&self, gid: &str) -> Result<(), String> {
        let result = self.call("nibiru.remove", vec![json!(gid)]).await;
        match result {
            Err(error) if error.starts_with("xtreme_rpc_") => Err(error),
            Err(error) => {
                tokio::time::sleep(Duration::from_millis(250)).await;
                match self.status(gid).await {
                    Ok(status) if status.status == "removed" => Ok(()),
                    Ok(_) => self
                        .call("nibiru.remove", vec![json!(gid)])
                        .await
                        .map(|_| ()),
                    Err(_) => Err(error),
                }
            }
            Ok(_) => Ok(()),
        }
    }

    pub async fn capabilities(&self) -> Result<Value, String> {
        self.call("nibiru.getCapabilities", vec![]).await
    }

    pub async fn remove_result(&self, gid: &str) -> Result<(), String> {
        self.call("nibiru.removeResult", vec![Value::String(gid.to_owned())])
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod torrent_destination_tests {
    use super::*;
    use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

    fn torrent_bytes() -> Vec<u8> {
        use nibiru_xtreme::bittorrent::metainfo::{build_info, Extras, Torrent};
        let info = build_info(
            "pack",
            16_384,
            &[
                (&["metadata.nfo"], b"metadata"),
                (&["movie.mkv"], b"movie"),
                (&["subs.srt"], b"subs"),
            ],
        );
        Torrent::from_info(&info, Extras::default())
            .unwrap()
            .to_torrent_file()
    }

    async fn server(
        destination: bool,
        selection: bool,
        adds: bool,
    ) -> (Endpoint, tokio::task::JoinHandle<Vec<Value>>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let task = tokio::spawn(async move {
            let mut requests = Vec::new();
            for _ in 0..if adds { 2 } else { 1 } {
                let (stream, _) = listener.accept().await.unwrap();
                let mut reader = BufReader::new(stream);
                let mut length = 0;
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).await.unwrap();
                    if line == "\r\n" {
                        break;
                    }
                    if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        length = value.trim().parse::<usize>().unwrap();
                    }
                }
                let mut body = vec![0; length];
                reader.read_exact(&mut body).await.unwrap();
                let request: Value = serde_json::from_slice(&body).unwrap();
                let result = if request["method"] == "nibiru.getVersion" {
                    let mut features = Vec::new();
                    if destination {
                        features.push("BitTorrent-Out");
                    }
                    if selection {
                        features.push("BitTorrent-Selective-Storage");
                    }
                    json!({"version":"0.2.9", "enabledFeatures":features})
                } else {
                    json!("0123456789abcdef")
                };
                let response =
                    json!({"jsonrpc":"2.0", "id":request["id"], "result":result}).to_string();
                let http = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    response.len(),
                    response
                );
                reader.get_mut().write_all(http.as_bytes()).await.unwrap();
                requests.push(request);
            }
            requests
        });
        (
            Endpoint {
                base_url: format!("http://127.0.0.1:{port}/jsonrpc"),
                secret: "test".into(),
                client: Client::new(),
            },
            task,
        )
    }

    #[tokio::test]
    async fn direct_protocols_preserve_destination_and_ssh_options() {
        for scheme in ["ftp", "ftps", "ftpes", "sftp"] {
            let (endpoint, captured) = server(false, false, false).await;
            let root = tempfile::tempdir().unwrap();
            let context = RequestContext {
                ssh_host_key: Some("SHA256:pin".into()),
                ssh_identity: Some("local-key".into()),
                ..Default::default()
            };
            endpoint
                .add_download(
                    &format!("{scheme}://user@files.test/original"),
                    &root.path().join("reserved (2).zip"),
                    4,
                    &context,
                    false,
                    0,
                )
                .await
                .unwrap();
            let calls = captured.await.unwrap();
            let options = &calls[0]["params"][2];
            assert_eq!(options["out"], "reserved (2).zip");
            assert_eq!(options["dir"], root.path().to_string_lossy().as_ref());
            assert!(options.get("split").is_none());
            if scheme == "sftp" {
                assert_eq!(options["ssh-host-key"], "SHA256:pin");
                assert_eq!(options["ssh-identity"], "local-key");
            } else {
                assert!(options.get("ssh-identity").is_none());
            }
        }
    }

    #[tokio::test]
    async fn torrent_rpc_uses_parent_and_the_exact_reserved_basename() {
        let (endpoint, requests) = server(true, true, true).await;
        let root = tempfile::tempdir().unwrap();
        let destination = root.path().join("O Resgate (1)");
        endpoint
            .add_bittorrent(&torrent_bytes(), &destination, &[2, 3], 123)
            .await
            .unwrap();
        let requests = requests.await.unwrap();
        let options = &requests[1]["params"][3];
        assert_eq!(options["dir"], root.path().to_string_lossy().as_ref());
        assert_eq!(options["out"], "O Resgate (1)");
        assert_eq!(options["select-file"], "2,3");
        assert_eq!(options["max-download-limit"], "123");
    }

    #[tokio::test]
    async fn unsupported_backend_cannot_silently_write_to_the_wrong_path() {
        let (endpoint, requests) = server(false, false, false).await;
        assert_eq!(
            endpoint
                .add_bittorrent(&torrent_bytes(), Path::new("Movie.mkv"), &[], 0)
                .await
                .unwrap_err(),
            "xtreme_torrent_destination_update_required"
        );
        assert_eq!(requests.await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn partial_selection_requires_a_backend_that_keeps_excluded_files_off_disk() {
        let (endpoint, requests) = server(true, false, false).await;
        assert_eq!(
            endpoint
                .add_bittorrent(&torrent_bytes(), Path::new("pack"), &[2], 0)
                .await
                .unwrap_err(),
            "xtreme_torrent_selection_update_required"
        );
        assert_eq!(requests.await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn full_selection_remains_compatible_with_older_backends() {
        let (endpoint, requests) = server(true, false, true).await;
        endpoint
            .add_bittorrent(&torrent_bytes(), Path::new("pack"), &[1, 2, 3], 0)
            .await
            .unwrap();
        assert_eq!(requests.await.unwrap().len(), 2);
    }
}

#[cfg(test)]
mod native_metalink_rpc_tests {
    use super::*;
    use nibiru_xtreme::{engine::Engine, logging::LogSink, rpc::RpcServer};
    use std::sync::{Arc, Mutex};
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    #[tokio::test]
    async fn real_rpc_rejects_corrupt_mirror_and_preserves_hashes_and_credentials() {
        let root = tempfile::tempdir().unwrap();
        let origin = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", origin.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let captured = seen.clone();
        let origin_task = tokio::spawn(async move {
            loop {
                let (mut socket, _) = origin.accept().await.unwrap();
                let captured = captured.clone();
                tokio::spawn(async move {
                    let mut request = Vec::new();
                    let mut buffer = [0_u8; 1024];
                    while !request.windows(4).any(|bytes| bytes == b"\r\n\r\n") {
                        let Ok(count) = socket.read(&mut buffer).await else {
                            return;
                        };
                        if count == 0 || request.len() + count > 32768 {
                            return;
                        }
                        request.extend_from_slice(&buffer[..count]);
                    }
                    let request = String::from_utf8_lossy(&request).into_owned();
                    let first = request.lines().next().unwrap_or_default();
                    let body = if first.split_whitespace().nth(1) == Some("/bad") {
                        b"abd"
                    } else {
                        b"abc"
                    };
                    let head_only = first.starts_with("HEAD ");
                    captured.lock().unwrap().push(request);
                    let header = "HTTP/1.1 200 OK\r\nContent-Length: 3\r\nETag: \"stable\"\r\nConnection: close\r\n\r\n";
                    if socket.write_all(header.as_bytes()).await.is_ok() && !head_only {
                        let _ = socket.write_all(body).await;
                    }
                });
            }
        });
        let log = Arc::new(LogSink::new(None).unwrap());
        let server = RpcServer::new(
            Engine::new(log.clone()).unwrap(),
            log,
            "test-secret".to_owned(),
        );
        let port = reserve_loopback_port(None).unwrap();
        let server_task = tokio::spawn(async move { server.serve(port).await });
        let endpoint = Endpoint {
            base_url: format!("http://127.0.0.1:{port}/jsonrpc"),
            secret: "test-secret".to_owned(),
            client: Client::builder()
                .timeout(Duration::from_secs(5))
                .build()
                .unwrap(),
        };
        let xml = format!(
            r#"<metalink xmlns="urn:ietf:params:xml:ns:metalink"><file name="sample.bin"><size>3</size><hash type="sha-256">ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad</hash><pieces length="2" type="sha-1"><hash>da23614e02469a0d7c7bd1bdab5c9c474b1904dc</hash><hash>84a516841ba77a5b4648de2cd0dfcb30ea46dbb4</hash></pieces><url priority="1">{base}/bad</url><url priority="2">{base}/good</url></file></metalink>"#
        );
        let file = nibiru_xtreme::metalink::parse(xml.as_bytes(), None)
            .unwrap()
            .remove(0);
        let descriptor = file.uri().unwrap();
        let destination = root.path().join("sample (1).bin");
        let mut context = RequestContext::default();
        context
            .headers
            .insert("Authorization".into(), "Bearer private".into());
        context
            .headers
            .insert("Cookie".into(), "sid=private".into());
        context
            .headers
            .insert("Referer".into(), "https://private.example/".into());
        let result = tokio::time::timeout(Duration::from_secs(45), async {
            endpoint.wait_ready().await.unwrap();
            let gid = endpoint
                .add_metalink_file(&descriptor, &destination, 1, &context, 0)
                .await
                .unwrap();
            loop {
                let status = endpoint.status(&gid).await.unwrap();
                assert_ne!(status.status, "error", "{status:?}");
                if status.status == "complete" {
                    assert_eq!(status.downloaded, 3);
                    break;
                }
                tokio::time::sleep(Duration::from_millis(25)).await;
            }
        })
        .await;
        server_task.abort();
        origin_task.abort();
        result.expect("Metalink RPC transfer did not complete");
        assert_eq!(fs::read(&destination).unwrap(), b"abc");
        assert!(!root.path().join("sample.bin").exists());
        assert!(!nibiru_xtreme::engine::metalink_staging_directory(&destination).exists());
        let requests = seen.lock().unwrap();
        assert!(requests
            .iter()
            .any(|request| request.starts_with("GET /bad ")));
        assert!(requests
            .iter()
            .any(|request| request.starts_with("GET /good ")));
        for request in requests.iter() {
            let request = request.to_ascii_lowercase();
            assert!(!request.contains("authorization:"));
            assert!(!request.contains("cookie:"));
            assert!(!request.contains("referer:"));
        }
    }
}
