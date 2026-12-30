use super::*;

pub(super) async fn fetch_torrent_file_bytes(
    state: &AppState,
    source: &str,
) -> Result<Vec<u8>, String> {
    let (proxy_url, proxy_username, proxy_password, dns_servers) = state
        .settings
        .lock()
        .map(|settings| {
            (
                settings
                    .proxy_enabled
                    .then(|| settings.proxy_url.clone())
                    .flatten(),
                settings.proxy_username.clone(),
                settings.proxy_password.clone(),
                if settings.dns_enabled {
                    settings.dns_servers.clone()
                } else {
                    Vec::new()
                },
            )
        })
        .map_err(|error| error.to_string())?;
    let client = DownloadEngine::network_client_builder(
        proxy_url.as_deref(),
        proxy_username.as_deref(),
        proxy_password.as_deref(),
        &dns_servers,
    )
    .map_err(|error| error.to_string())?
    .build()
    .map_err(|error| error.to_string())?;
    let response = client
        .get(source)
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?;
    read_response_limited(response, 32 * 1024 * 1024, "torrent_file_payload_too_large").await
}
