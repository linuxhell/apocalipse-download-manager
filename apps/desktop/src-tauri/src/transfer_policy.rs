//! User-controlled transfer rules, recovery and origin-bound server identities.
use super::*;
use serde_json::{json, Value};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct Policy {
    pub reserve_mib: u64,
    pub resume_interrupted: bool,
    pub require_sha256: bool,
    pub servers: Vec<Server>,
    pub rules: Vec<Rule>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Server {
    pub origin: String,
    pub fingerprint: String,
    pub identity: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Rule {
    host: String,
    extension: String,
    priority: i8,
    limit_kib: u64,
}

fn origin(source: &str) -> Option<String> {
    let url = url::Url::parse(source).ok()?;
    let default = match url.scheme() {
        "ftp" | "ftpes" => 21,
        "ftps" => 990,
        "sftp" => 22,
        _ => return None,
    };
    Some(format!(
        "{}://{}:{}",
        url.scheme(),
        url.host_str()?.to_ascii_lowercase(),
        url.port().unwrap_or(default)
    ))
}

impl Policy {
    fn validate(&mut self) -> Result<(), String> {
        if self.reserve_mib > 1_048_576 || self.servers.len() > 128 || self.rules.len() > 256 {
            return Err("invalid_policy_limits".into());
        }
        let mut known = HashSet::new();
        for server in &mut self.servers {
            let u = url::Url::parse(&server.origin).map_err(|_| "invalid_server")?;
            if !u.username().is_empty()
                || u.password().is_some()
                || !matches!(u.path(), "" | "/")
                || u.query().is_some()
                || u.fragment().is_some()
            {
                return Err("server_origin_only".into());
            }
            server.origin = origin(&server.origin).ok_or("invalid_server")?;
            if !known.insert(server.origin.clone()) {
                return Err("duplicate_server".into());
            }
            if u.scheme() == "sftp" {
                let pin = server
                    .fingerprint
                    .strip_prefix("SHA256:")
                    .ok_or("sftp_host_key_required")?;
                if !base64::engine::general_purpose::STANDARD_NO_PAD
                    .decode(pin)
                    .is_ok_and(|v| v.len() == 32)
                {
                    return Err("invalid_sftp_fingerprint".into());
                }
                if !server.identity.is_empty() && !Path::new(&server.identity).is_absolute() {
                    return Err("invalid_identity_path".into());
                }
            } else {
                server.fingerprint.clear();
                server.identity.clear();
            }
        }
        for rule in &mut self.rules {
            rule.host = rule.host.trim().to_ascii_lowercase();
            rule.extension = rule
                .extension
                .trim()
                .trim_start_matches('.')
                .to_ascii_lowercase();
            if rule.host.is_empty() && rule.extension.is_empty()
                || !(-10..=10).contains(&rule.priority)
                || rule.limit_kib > 10485760
                || !rule.extension.bytes().all(|c| c.is_ascii_alphanumeric())
                || !rule.host.is_empty() && url::Host::parse(&rule.host).is_err()
            {
                return Err("invalid_transfer_rule".into());
            }
        }
        Ok(())
    }
    pub fn server(&self, source: &str) -> Option<&Server> {
        let key = origin(source)?;
        self.servers.iter().find(|s| s.origin == key)
    }
    pub fn apply(&self, t: &mut DownloadTask) {
        let host = host_from_url(&t.source).unwrap_or_default();
        let ext = t
            .destination
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default();
        if let Some(r) = self.rules.iter().find(|r| {
            (r.host.is_empty() || r.host.eq_ignore_ascii_case(&host))
                && (r.extension.is_empty() || r.extension.eq_ignore_ascii_case(ext))
        }) {
            if t.priority == 0 {
                t.priority = r.priority;
            }
            if r.limit_kib > 0 && t.bandwidth_limit.is_none() {
                t.bandwidth_limit = r.limit_kib.checked_mul(1024);
            }
        }
    }
    pub fn preflight(&self, task: &DownloadTask, kind: DownloadKind) -> Result<(), String> {
        if self.require_sha256
            && kind == DownloadKind::Http
            && task.metalink_descriptor.is_none()
            && task.companion_audio_url.is_none()
            && task.sha256.is_none()
        {
            return Err("expected_sha256_required".into());
        }
        if self.reserve_mib == 0 {
            return Ok(());
        }
        let root = task
            .destination
            .ancestors()
            .skip(1)
            .find(|p| p.is_dir())
            .ok_or("volume_unavailable")?;
        let available = fs2::available_space(root).map_err(|e| e.to_string())?;
        let needed = task
            .expected_size
            .or(task.total)
            .unwrap_or_default()
            .saturating_sub(task.received);
        if available
            < self
                .reserve_mib
                .saturating_mul(1 << 20)
                .saturating_add(needed)
        {
            return Err("insufficient_reserved_space".into());
        }
        Ok(())
    }
}

#[tauri::command]
pub(super) fn transfer_preferences(state: State<'_, AppState>) -> Result<Value, String> {
    let settings = state.settings.lock().map_err(|e| e.to_string())?;
    Ok(json!({"policy":settings.transfer_policy,"recovery":state.recovery}))
}
#[tauri::command]
pub(super) fn save_transfer_preferences(
    state: State<'_, AppState>,
    mut policy: Policy,
) -> Result<(), String> {
    policy.validate()?;
    let mut settings = state.settings.lock().map_err(|e| e.to_string())?;
    let mut next = settings.clone();
    next.transfer_policy = policy;
    save_settings(&state, &next)?;
    *settings = next;
    Ok(())
}

#[tauri::command]
pub(super) async fn transfer_diagnostics(
    state: State<'_, AppState>,
    id: DownloadId,
) -> Result<Value, String> {
    let snapshot = state
        .transfer_stats
        .lock()
        .map_err(|e| e.to_string())?
        .get(&id)
        .cloned();
    let capabilities = if let Some(endpoint) = running_xtreme_endpoint(&state) {
        endpoint.capabilities().await.ok()
    } else {
        None
    };
    Ok(json!({"stats":snapshot,"capabilities":capabilities}))
}

#[tauri::command]
pub(super) fn renew_download_url(
    state: State<'_, AppState>,
    id: DownloadId,
    source: String,
) -> Result<(), String> {
    let mut queue = state.queue.lock().map_err(|e| e.to_string())?;
    let task = queue
        .iter_mut()
        .find(|t| t.id == id)
        .ok_or("download_not_found")?;
    if !matches!(
        task.state,
        DownloadState::Paused | DownloadState::Failed { .. }
    ) || task.xtreme_gid.is_some()
        || task.metalink_descriptor.is_some()
        || task.companion_audio_url.is_some()
        || task.is_live
        || task.destination.exists()
        || state
            .workers
            .lock()
            .map_err(|e| e.to_string())?
            .contains_key(&id)
    {
        return Err("renew_requires_stopped_segmented_task".into());
    }
    let old = url::Url::parse(&task.source).map_err(|_| "invalid_url")?;
    let new = url::Url::parse(&source).map_err(|_| "invalid_url")?;
    if classify_url(&task.source) != Some(DownloadKind::Http)
        || classify_url(&source) != Some(DownloadKind::Http)
        || old.origin() != new.origin()
        || old.path() != new.path()
        || !new.username().is_empty()
        || new.password().is_some()
        || new.fragment().is_some()
    {
        return Err("renew_same_origin_path_only".into());
    }
    let previous = std::mem::replace(&mut task.source, new.to_string());
    if let Err(error) = save_queue(&state, &queue) {
        queue.iter_mut().find(|t| t.id == id).unwrap().source = previous;
        return Err(error);
    }
    Ok(())
}

// Profiles deliberately omit trusted hosts, local key paths and credentials.
#[tauri::command]
pub(super) fn transfer_profile(export: Option<Policy>) -> Result<Option<Policy>, String> {
    let dialog = rfd::FileDialog::new().add_filter("JSON", &["json"]);
    if let Some(mut policy) = export {
        policy.servers.clear();
        policy.validate()?;
        if let Some(path) = dialog.set_file_name("transfer-profile.json").save_file() {
            let data = serde_json::to_vec_pretty(&policy).map_err(|e| e.to_string())?;
            write_file_atomically(&path, &data).map_err(|e| e.to_string())?;
        }
        return Ok(None);
    }
    let Some(path) = dialog.pick_file() else {
        return Ok(None);
    };
    let mut data = Vec::new();
    fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(131073)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() > 131072 {
        return Err("profile_too_large".into());
    }
    let mut policy: Policy = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
    policy.servers.clear();
    policy.validate()?;
    Ok(Some(policy))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn server_keys_are_port_specific() {
        assert_eq!(
            origin("sftp://user@example.org/a"),
            origin("sftp://example.org:22")
        );
        assert_ne!(
            origin("sftp://example.org:2222"),
            origin("sftp://example.org")
        );
        let mut p = Policy::default();
        p.servers.push(Server {
            origin: "sftp://user:password@example.org".into(),
            fingerprint: String::new(),
            identity: String::new(),
        });
        assert!(p.validate().is_err());
    }
    #[test]
    fn rules_do_not_override_explicit_limits() {
        let mut p = Policy::default();
        p.rules.push(Rule {
            host: "example.org".into(),
            extension: ".ZIP".into(),
            priority: 3,
            limit_kib: 42,
        });
        p.validate().unwrap();
        let mut task = DownloadTask::new("https://example.org/file", "file.zip");
        task.bandwidth_limit = Some(1);
        p.apply(&mut task);
        assert_eq!((task.priority, task.bandwidth_limit), (3, Some(1)));
    }
}
