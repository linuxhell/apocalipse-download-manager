use super::*;

pub(super) async fn run_download(
    app: tauri::AppHandle,
    id: DownloadId,
    mut request: DownloadRequest,
    mirrors: Vec<String>,
    mut cancellation: oneshot::Receiver<()>,
) {
    diagnostic_log(
        &app.state::<AppState>(),
        "INFO",
        "http.start",
        &format!("task={id} url={}", redact_url(&request.url)),
    );
    log_network_route(&app.state::<AppState>(), &id.to_string(), "NativeHttp").await;
    let audio_job = match audio_conversion::prepare(&app, id) {
        Ok(job) => job,
        Err(error) => {
            update_task(&app, id, true, |task| {
                task.state = DownloadState::Failed { message: error }
            });
            if let Ok(mut workers) = app.state::<AppState>().workers.lock() {
                workers.remove(&id);
            }
            start_next_queued(&app);
            return;
        }
    };
    if let Some(job) = &audio_job {
        request.destination = job.source.clone();
        if job.source.is_file() {
            update_task(&app, id, true, |task| task.state = DownloadState::Verifying);
            let result = tokio::select! {
                _ = &mut cancellation => return,
                result = audio_conversion::convert(job) => result,
            };
            update_task(&app, id, true, |task| match result {
                Ok(bytes) => {
                    task.state = DownloadState::Completed;
                    task.received = bytes;
                    task.total = Some(bytes);
                    task.progress_percent = Some(100.0);
                    task.completed_at = Some(epoch_seconds());
                    task.download_speed = Some(0);
                    task.sha256 = None;
                    task.integrity_verified = false;
                }
                Err(message) => task.state = DownloadState::Failed { message },
            });
            if let Ok(mut workers) = app.state::<AppState>().workers.lock() {
                workers.remove(&id);
            }
            start_next_queued(&app);
            return;
        }
    }

    update_task(&app, id, true, |task| {
        task.state = DownloadState::Inspecting;
        task.download_speed = Some(0);
        task.upload_speed = Some(0);
    });
    let network = app
        .state::<AppState>()
        .settings
        .lock()
        .ok()
        .map(|settings| {
            let proxy = settings.proxy_enabled.then(|| {
                (
                    settings.proxy_url.clone(),
                    settings.proxy_username.clone(),
                    settings.proxy_password.clone(),
                )
            });
            let dns = if settings.dns_enabled {
                settings.dns_servers.clone()
            } else {
                Vec::new()
            };
            (proxy, dns)
        });
    let request_host = host_from_url(&request.url);
    let mut previous_perf_rate: Option<u64> = None;
    let mut sustainable_peak = 0_u64;
    let mut completed_ok = false;
    let build_engine = |network: &Option<(
        Option<(Option<String>, Option<String>, Option<String>)>,
        Vec<std::net::IpAddr>,
    )>| match network {
        Some((proxy, dns)) => {
            let (url, username, password) = proxy.clone().unwrap_or_default();
            DownloadEngine::with_network(
                url.as_deref(),
                username.as_deref(),
                password.as_deref(),
                dns,
            )
        }
        None => DownloadEngine::new(),
    };
    let engine = match build_engine(&network) {
        Ok(engine) => engine,
        Err(error) => {
            diagnostic_log(
                &app.state::<AppState>(),
                "ERROR",
                "http.engine",
                &format!("task={id} error={error}"),
            );
            update_task(&app, id, true, |task| {
                task.state = DownloadState::Failed {
                    message: error.to_string(),
                }
            });
            return;
        }
    };
    let (events, mut receiver) = mpsc::channel(64);
    let retry_request = request.clone();
    let retry_mirrors = mirrors.clone();
    let mut download = Box::pin(download_with_mirrors(engine, request, mirrors, events));
    let mut was_cancelled = false;
    let mut active_connections = 1_usize;
    let mut perf_last_at = Instant::now();
    let mut perf_last_bytes = 0_u64;
    // 429 from the remote host is near-certain to be transient (the host's own
    // request-rate policy, not a problem with this download), and some hosts
    // trip it on their own: uupdump.net's get.php can rate-limit the real
    // download request if the browser extension's own prehook probe of the
    // same URL moments earlier counted against the same window. Previously
    // this left the task sitting in Failed until a person clicked retry by
    // hand - often succeeding instantly once the host's window passed, which
    // a short backoff can just as well wait out automatically.
    let mut rate_limit_retries_remaining: u8 = 3;
    loop {
        tokio::select! {
            biased;
            _ = &mut cancellation => {
                was_cancelled = true;
                break;
            },
            result = &mut download => {
                match result {
                    Ok(()) => {
                        let converted_bytes = if let Some(job) = &audio_job {
                            update_task(&app, id, true, |task| { task.state = DownloadState::Verifying; task.download_speed = Some(0); });
                            let conversion = tokio::select! {
                                _ = &mut cancellation => { was_cancelled = true; break; },
                                result = audio_conversion::convert(job) => result,
                            };
                            match conversion {
                                Ok(bytes) => Some(bytes),
                                Err(error) => {
                                    update_task(&app, id, true, |task| task.state = DownloadState::Failed { message: error });
                                    break;
                                }
                            }
                        } else { None };
                        completed_ok = true;
                        diagnostic_log(&app.state::<AppState>(), "INFO", "http.completed", &format!("task={id}"));
                        update_task(&app, id, true, |task| {
                            task.state = DownloadState::Completed;
                            task.integrity_verified = retry_request.expected_sha256.is_some();
                            if let Some(bytes) = converted_bytes { task.received = bytes; task.total = Some(bytes); task.progress_percent = Some(100.0); task.sha256 = None; task.integrity_verified = false; }
                            task.download_speed = Some(0);
                            task.upload_speed = Some(0);
                            task.completed_at = Some(epoch_seconds());
                        });
                        maybe_auto_extract_completed(&app, id);
                    },
                    Err(error) => {
                        let is_rate_limited = is_rate_limited_error(&error);
                        if is_rate_limited && rate_limit_retries_remaining > 0 {
                            rate_limit_retries_remaining -= 1;
                            diagnostic_log(&app.state::<AppState>(), "WARN", "http.rate_limited_retry", &format!("task={id} error={error} retries_remaining={rate_limit_retries_remaining}"));
                            tokio::select! {
                                biased;
                                _ = &mut cancellation => {
                                    was_cancelled = true;
                                    break;
                                }
                                _ = tokio::time::sleep(Duration::from_secs(8)) => {}
                            }
                            let (retry_events, retry_receiver) = mpsc::channel(64);
                            receiver = retry_receiver;
                            let retry_engine = match build_engine(&network) {
                                Ok(engine) => engine,
                                Err(error) => {
                                    diagnostic_log(&app.state::<AppState>(), "ERROR", "http.engine", &format!("task={id} error={error}"));
                                    update_task(&app, id, true, |task| {
                                        task.state = DownloadState::Failed { message: error.to_string() }
                                    });
                                    break;
                                }
                            };
                            download = Box::pin(download_with_mirrors(retry_engine, retry_request.clone(), retry_mirrors.clone(), retry_events));
                            continue;
                        }
                        diagnostic_log(&app.state::<AppState>(), "ERROR", "http.failed", &format!("task={id} error={error}"));
                        update_task(&app, id, true, |task| {
                            task.state = DownloadState::Failed { message: error.to_string() };
                            task.download_speed = Some(0);
                            task.upload_speed = Some(0);
                        });
                    },
                }
                break;
            }
            event = receiver.recv() => match event {
                Some(DownloadEvent::Started { resumed_at, total, connections, resume_supported }) => {
                    active_connections = connections;
                    perf_last_at = Instant::now();
                    perf_last_bytes = resumed_at;
                    diagnostic_log(&app.state::<AppState>(), "INFO", "http.mode", &format!("task={id} connections={connections} segmented={}", connections > 1));
                    app.state::<AppState>().diagnostics.record(
                        "http.transfer_started",
                        "INFO",
                        None,
                        Some(&id.to_string()),
                        serde_json::json!({
                            "resumedBytes": resumed_at,
                            "totalBytes": total,
                            "activeConnections": connections,
                            "resumeSupported": resume_supported,
                            "mode": if connections > 1 { "segmented" } else { "single" }
                        }),
                    );
                    update_task(&app, id, true, |task| {
                        task.state = DownloadState::Downloading;
                        task.received = resumed_at;
                        task.total = total;
                        task.download_speed = Some(0);
                        task.upload_speed = Some(0);
                        task.resume_supported = Some(resume_supported);
                    });
                },
                Some(DownloadEvent::Progress { received, total }) => {
                    update_task(&app, id, false, |task| {
                        task.received = received;
                        task.total = total;
                    });
                    let elapsed = perf_last_at.elapsed();
                    if elapsed >= Duration::from_millis(350) {
                        let elapsed_ms = elapsed.as_millis() as u64;
                        let interval_bytes = received.saturating_sub(perf_last_bytes);
                        let bytes_per_second = if elapsed_ms > 0 {
                            interval_bytes.saturating_mul(1000) / elapsed_ms
                        } else {
                            0
                        };
                        if let Some(previous) = previous_perf_rate {
                            sustainable_peak = sustainable_peak.max(previous.min(bytes_per_second));
                        }
                        previous_perf_rate = Some(bytes_per_second);
                        update_task(&app, id, false, |task| {
                            task.download_speed = Some(bytes_per_second);
                        });
                        app.state::<AppState>().diagnostics.record(
                            "http.performance_sample",
                            "INFO",
                            None,
                            Some(&id.to_string()),
                            serde_json::json!({
                                "receivedBytes": received,
                                "totalBytes": total,
                                "intervalBytes": interval_bytes,
                                "intervalMs": elapsed_ms,
                                "bytesPerSecond": bytes_per_second,
                                "displayBytesPerSecond": bytes_per_second,
                                "speedSource": "native-http",
                                "activeConnections": active_connections
                            }),
                        );
                        perf_last_at = Instant::now();
                        perf_last_bytes = received;
                    }
                },
                Some(DownloadEvent::Diagnostic { event, detail }) => {
                    if event == "http.connection_admission" {
                        if let Some(connections) = detail
                            .get("admittedConnections")
                            .and_then(serde_json::Value::as_u64)
                        {
                            active_connections = connections.max(1) as usize;
                        }
                    }
                    app.state::<AppState>().diagnostics.record(
                        event,
                        "INFO",
                        None,
                        Some(&id.to_string()),
                        detail,
                    );
                },
                Some(DownloadEvent::Completed { bytes }) => update_task(&app, id, true, |task| {
                    task.received = bytes;
                    task.total = Some(bytes);
                    task.download_speed = Some(0);
                    task.upload_speed = Some(0);
                    task.state = if audio_job.is_some() { DownloadState::Verifying } else { DownloadState::Completed };
                    if audio_job.is_none() { task.completed_at = Some(epoch_seconds()); }
                }),
                None => break,
            }
        }
    }
    if completed_ok && sustainable_peak > 0 {
        learn_http_capacity(
            &app.state::<AppState>(),
            request_host.as_deref(),
            sustainable_peak,
        );
    }
    if !was_cancelled {
        if let Ok(mut workers) = app.state::<AppState>().workers.lock() {
            workers.remove(&id);
        }
        start_next_queued(&app);
    }
}

/// True only for an actual HTTP 429 response. Matching "429" anywhere in the
/// error text also matched the request URL that reqwest embeds in every
/// status error (`.../file-14290.zip`, `?id=4291`) and byte counts in
/// `incomplete download: received 4290 of ...`, so an ordinary 404 or a
/// truncated transfer was retried three times with 8 s waits.
pub(super) fn is_rate_limited_error(error: &anyhow::Error) -> bool {
    error.chain().any(|cause| {
        cause
            .downcast_ref::<reqwest::Error>()
            .and_then(reqwest::Error::status)
            .is_some_and(|status| status == reqwest::StatusCode::TOO_MANY_REQUESTS)
            || cause.to_string().contains("status 429 Too Many Requests")
    })
}

pub(super) async fn download_with_mirrors(
    engine: DownloadEngine,
    request: DownloadRequest,
    mirrors: Vec<String>,
    events: mpsc::Sender<DownloadEvent>,
) -> anyhow::Result<()> {
    let sources = engine.verified_sources(&request, &mirrors).await;
    engine.download_from_sources(request, sources, events).await
}

pub(super) fn start_download(
    app: &tauri::AppHandle,
    state: &AppState,
    task: DownloadTask,
    kind: DownloadKind,
) -> Result<(), String> {
    // A scheduler snapshot may outlive removal. Register only a task still queued.
    let queue = state.queue.lock().map_err(|error| error.to_string())?;
    let Some(task) = queued_task_for_start(&queue, task.id) else {
        return Ok(());
    };
    let mut workers = state.workers.lock().map_err(|error| error.to_string())?;
    if workers.contains_key(&task.id) {
        return Err("download_already_running".to_owned());
    }
    let limits = state
        .settings
        .lock()
        .map_err(|error| error.to_string())?
        .clone();
    if workers.len() >= limits.max_active_downloads.clamp(1, 20) {
        return Ok(());
    }
    if let Err(message) = limits.transfer_policy.preflight(&task, kind) {
        drop(workers);
        drop(queue);
        update_task(app, task.id, true, |item| {
            item.state = DownloadState::Failed {
                message: message.clone(),
            }
        });
        return Err(message);
    }
    let (cancel, cancelled) = oneshot::channel();
    workers.insert(task.id, cancel);
    drop(workers);
    drop(queue);
    diagnostic_log(
        state,
        "INFO",
        "task.dispatched",
        &format!("task={} engine={kind:?}", task.id),
    );
    if task.metalink_descriptor.is_some() {
        if limits.dns_enabled {
            update_task(app, task.id, true, |item| {
                item.state = DownloadState::Failed {
                    message: "metalink_custom_dns_unsupported".to_owned(),
                };
            });
            release_worker_slot(app, task.id);
        } else {
            tauri::async_runtime::spawn(run_xtreme_download(
                app.clone(),
                task.id,
                task,
                DownloadKind::Http,
                cancelled,
            ));
        }
        return Ok(());
    }
    if kind == DownloadKind::Metalink {
        tauri::async_runtime::spawn(run_metalink_manifest(app.clone(), task.id, task, cancelled));
        return Ok(());
    }
    if kind == DownloadKind::Http && task.companion_audio_url.is_some() {
        tauri::async_runtime::spawn(run_adaptive_social_download(
            app.clone(),
            task.id,
            task,
            cancelled,
        ));
        return Ok(());
    }
    if matches!(kind, DownloadKind::Torrent | DownloadKind::Magnet) {
        diagnostic_log(
            state,
            "INFO",
            "xtreme.dispatched",
            &format!("task={} engine={kind:?}", task.id),
        );
        tauri::async_runtime::spawn(run_xtreme_download(
            app.clone(),
            task.id,
            task,
            kind,
            cancelled,
        ));
        return Ok(());
    }
    let special_http_request = kind == DownloadKind::Http
        && state
            .request_identities
            .lock()
            .ok()
            .and_then(|items| items.get(&task.id).cloned())
            .is_some_and(|identity| {
                !identity.request_method.eq_ignore_ascii_case("GET")
                    || identity
                        .request_body
                        .as_deref()
                        .is_some_and(|body| !body.is_empty())
            });
    let xtreme_http_network_compatible =
        !limits.dns_enabled && (!limits.proxy_enabled || xtreme_http_proxy_url(&limits).is_some());
    let needs_native_integrity = native_http_integrity_route(&task);
    let native_http_compatibility = kind == DownloadKind::Http
        && (requires_native_http_compatibility(&task.source)
            || special_http_request
            || !xtreme_http_network_compatible
            || needs_native_integrity
            || audio_conversion::format(task.format_selection.as_deref()).is_some());
    if native_http_compatibility {
        diagnostic_log(
            state,
            "INFO",
            "http.native_compatibility_route",
            &format!(
                "task={} reason={} host={}",
                task.id,
                if needs_native_integrity {
                    "mirrors_or_sha256"
                } else {
                    "xtreme_rpc_compatibility"
                },
                host_from_url(&task.source).unwrap_or_default()
            ),
        );
    }
    if !native_http_compatibility && matches!(kind, DownloadKind::Http | DownloadKind::Ftp) {
        diagnostic_log(
            state,
            "INFO",
            "xtreme.dispatched",
            &format!("task={} engine={kind:?}", task.id),
        );
        tauri::async_runtime::spawn(run_xtreme_download(
            app.clone(),
            task.id,
            task,
            kind,
            cancelled,
        ));
        return Ok(());
    }
    if kind == DownloadKind::Http {
        let identity = state
            .request_identities
            .lock()
            .ok()
            .and_then(|items| items.get(&task.id).cloned());
        let configured_connections =
            if limits.adaptive_efficiency && limits.max_active_downloads <= 3 && task.priority >= 0
            {
                limits.connections_per_download.max(16)
            } else {
                limits.connections_per_download
            };
        let host_rule = host_rule_for_url(&limits, &task.source).cloned();
        let connections = task
            .connections_override
            .or_else(|| host_rule.as_ref().and_then(|rule| rule.connections))
            .unwrap_or_else(|| configured_connections.clamp(1, 32))
            .clamp(1, 32);
        let mut headers = Vec::new();
        if let Some(referer) = task.referer.as_ref() {
            headers.push(("Referer".to_owned(), referer.clone()));
        }
        if let Some(user_agent) = host_rule
            .as_ref()
            .and_then(|rule| rule.user_agent.as_ref())
            .or(limits.user_agent.as_ref())
            .or_else(|| identity.as_ref().and_then(|item| item.user_agent.as_ref()))
        {
            headers.push(("User-Agent".to_owned(), user_agent.clone()));
        }
        if let Some(cookie) = identity
            .as_ref()
            .and_then(|item| item.cookie_header.as_ref())
        {
            headers.push(("Cookie".to_owned(), cookie.clone()));
        }
        if let Some(content_type) = identity
            .as_ref()
            .and_then(|item| item.request_content_type.as_ref())
        {
            headers.push(("Content-Type".to_owned(), content_type.clone()));
        }
        if let Some(credential) =
            effective_credential_for_download(&limits, &task.source, task.referer.as_deref())
        {
            let basic = BASE64.encode(format!("{}:{}", credential.username, credential.password));
            headers.push(("Authorization".to_owned(), format!("Basic {basic}")));
        }
        let mirrors = task.mirrors.clone();
        let capacity_host = host_from_url(&task.source);
        let host_capacity_hint_bps = capacity_host
            .as_ref()
            .and_then(|host| limits.http_host_capacities.get(host))
            .map(|estimate| estimate.bytes_per_second)
            .filter(|value| *value > 0);
        let network_capacity_hint_bps = (limits.http_global_capacity.bytes_per_second > 0)
            .then_some(limits.http_global_capacity.bytes_per_second);
        let request = DownloadRequest {
            url: task.source,
            destination: task.destination,
            overwrite: false,
            connections,
            adaptive_connections: task.connections_override.is_none()
                && host_rule
                    .as_ref()
                    .and_then(|rule| rule.connections)
                    .is_none(),
            network_capacity_hint_bps,
            host_capacity_hint_bps,
            method: identity
                .as_ref()
                .map(|item| item.request_method.clone())
                .unwrap_or_else(|| "GET".to_owned()),
            body: identity.and_then(|item| item.request_body.map(String::into_bytes)),
            headers,
            expected_size: task.expected_size,
            expected_sha256: task.sha256.clone(),
            limiters: {
                let mut limiters = vec![state.global_bandwidth_limiter.clone()];
                let task_limiter =
                    state
                        .download_bandwidth_limiters
                        .lock()
                        .ok()
                        .and_then(|mut items| {
                            let limit = task
                                .bandwidth_limit
                                .or_else(|| {
                                    host_rule.as_ref().and_then(|rule| rule.bandwidth_limit)
                                })
                                .unwrap_or_default();
                            if limit == 0 {
                                items.remove(&task.id);
                                None
                            } else {
                                let limiter = items
                                    .entry(task.id)
                                    .or_insert_with(|| Arc::new(BandwidthLimiter::new(limit)))
                                    .clone();
                                limiter.set_limit(limit);
                                Some(limiter)
                            }
                        });
                if let Some(limiter) = task_limiter {
                    limiters.push(limiter);
                }
                limiters
            },
        };
        tauri::async_runtime::spawn(run_download(
            app.clone(),
            task.id,
            request,
            mirrors,
            cancelled,
        ));
    } else {
        tauri::async_runtime::spawn(run_external_download(
            app.clone(),
            task.id,
            task,
            kind,
            cancelled,
        ));
    }
    Ok(())
}

/// Mirrors and an expected SHA-256 are only honored by the native HTTP
/// engine: the xtreme route hands `xtreme.addUri` the primary URL alone and no
/// `checksum` option. Before this, an HTTP task (the default xtreme route)
/// silently dropped its mirrors - manual ones, Metalink ones and the
/// auto-discovered Apache/GNU ones - and a Metalink file's SHA-256 was never
/// checked, yet the task still ended "Completed". The native engine probes
/// each mirror's identity before striping across it and refuses to promote
/// a `.part` whose digest does not match.
pub(super) fn native_http_integrity_route(task: &DownloadTask) -> bool {
    !task.mirrors.is_empty()
        || task
            .sha256
            .as_deref()
            .is_some_and(|value| !value.is_empty())
}
