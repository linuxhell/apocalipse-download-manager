//! Explains why a server refused the pieces of an HLS video.
//!
//! N_m3u8DL-RE only reports "403". After such a failure this asks for the
//! playlist and its first piece once more, with the same headers, and records
//! what the server answered. It never changes the download itself.
use std::time::Duration;

/// Response headers that help explain a refusal and carry no credentials.
const SAFE_HEADERS: &[&str] = &[
    "server",
    "content-type",
    "content-length",
    "retry-after",
    "via",
    "x-cache",
    "cf-ray",
    "cf-mitigated",
    "x-error",
    "x-reason",
];
const BODY_LIMIT: usize = 600;

/// The HTTP status N_m3u8DL-RE printed when a request was refused.
pub fn refused_status(engine_output: &str) -> Option<u16> {
    let marker = "does not indicate success: ";
    let start = engine_output.find(marker)? + marker.len();
    let digits: String = engine_output[start..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits
        .parse()
        .ok()
        .filter(|status| (400..600).contains(status))
}

/// Request headers and proxy, read back from the engine's own command line so
/// the check sends exactly what the engine sent.
#[derive(Clone, Default)]
pub struct Request {
    pub headers: Vec<(String, String)>,
    pub proxy: Option<String>,
}

impl Request {
    pub fn from_command(command: &std::process::Command) -> Self {
        let arguments: Vec<String> = command
            .get_args()
            .map(|value| value.to_string_lossy().into_owned())
            .collect();
        let mut request = Self::default();
        for pair in arguments.windows(2) {
            match pair[0].as_str() {
                "-H" => {
                    if let Some((name, value)) = pair[1].split_once(':') {
                        request
                            .headers
                            .push((name.trim().to_owned(), value.trim().to_owned()));
                    }
                }
                "--custom-proxy" => request.proxy = Some(pair[1].clone()),
                _ => {}
            }
        }
        request
    }

    fn without(&self, names: &[&str]) -> Vec<(String, String)> {
        self.headers
            .iter()
            .filter(|(name, _)| !names.iter().any(|other| name.eq_ignore_ascii_case(other)))
            .cloned()
            .collect()
    }
}

struct Answer {
    status: u16,
    headers: String,
    body: Vec<u8>,
    url: url::Url,
}

async fn ask(
    client: &reqwest::Client,
    url: &url::Url,
    headers: &[(String, String)],
    limit: usize,
) -> Result<Answer, String> {
    let mut request = client.get(url.clone());
    for (name, value) in headers {
        request = request.header(name.as_str(), value.as_str());
    }
    let mut response = request.send().await.map_err(|error| {
        if error.is_timeout() {
            "timeout"
        } else if error.is_connect() {
            "connect_failed"
        } else {
            "request_failed"
        }
        .to_owned()
    })?;
    let shown = SAFE_HEADERS
        .iter()
        .filter_map(|name| {
            let value = response.headers().get(*name)?.to_str().ok()?;
            Some(format!(
                "{name}={}",
                value.chars().take(100).collect::<String>()
            ))
        })
        .collect::<Vec<_>>()
        .join("; ");
    let status = response.status().as_u16();
    let final_url = response.url().clone();
    let mut body = Vec::new();
    while body.len() < limit {
        match response.chunk().await {
            Ok(Some(chunk)) => body.extend_from_slice(&chunk),
            _ => break,
        }
    }
    body.truncate(limit);
    Ok(Answer {
        status,
        headers: shown,
        body,
        url: final_url,
    })
}

/// The best variant of a master playlist, or the first piece of a media one.
fn next_address(playlist: &str, base: &url::Url) -> Option<(bool, url::Url)> {
    let mut best: Option<(u64, &str)> = None;
    let mut bandwidth = None;
    for line in playlist.lines().map(str::trim) {
        if let Some(attributes) = line.strip_prefix("#EXT-X-STREAM-INF:") {
            bandwidth = Some(
                attributes
                    .split(',')
                    .find_map(|part| part.trim().strip_prefix("BANDWIDTH="))
                    .and_then(|value| value.parse().ok())
                    .unwrap_or(0),
            );
        } else if !line.is_empty() && !line.starts_with('#') {
            match bandwidth.take() {
                Some(rate) if best.is_none_or(|(current, _)| rate > current) => {
                    best = Some((rate, line));
                }
                Some(_) => {}
                None if best.is_none() => return Some((false, base.join(line).ok()?)),
                None => {}
            }
        }
    }
    best.and_then(|(_, line)| Some((true, base.join(line).ok()?)))
}

/// Error pages may repeat the signed address or the visitor's IP.
fn readable_body(bytes: &[u8]) -> String {
    let binary = bytes
        .iter()
        .filter(|byte| **byte == 0 || **byte >= 0x80)
        .count();
    if binary * 10 > bytes.len() {
        return "<binary>".to_owned();
    }
    String::from_utf8_lossy(bytes)
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|word| !word.is_empty())
        .map(|word| {
            let word = match word.split_once('?') {
                Some((start, query)) if query.contains('=') => format!("{start}?<redacted>"),
                _ => word.to_owned(),
            };
            let address = word
                .split(|c: char| !(c.is_ascii_hexdigit() || c == '.' || c == ':'))
                .find(|part| part.parse::<std::net::IpAddr>().is_ok())
                .map(str::to_owned);
            match address {
                Some(address) => word.replace(&address, "<ip>"),
                None => word,
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn describe(label: &str, result: &Result<Answer, String>) -> String {
    match result {
        Ok(answer) if answer.status >= 400 => format!(
            "{label}: status={} headers=[{}] body_start={:?}",
            answer.status,
            answer.headers,
            readable_body(&answer.body)
        ),
        Ok(answer) => format!(
            "{label}: status={} headers=[{}]",
            answer.status, answer.headers
        ),
        Err(error) => format!("{label}: error={error}"),
    }
}

fn client_for(request: &Request) -> Option<reqwest::Client> {
    let mut builder = reqwest::Client::builder().timeout(Duration::from_secs(8));
    if let Some(proxy) = request.proxy.as_deref() {
        builder = builder.proxy(reqwest::Proxy::all(proxy).ok()?);
    }
    builder.build().ok()
}

/// DASH and Smooth Streaming manifests declare DRM. Without this check the
/// engine reports success and leaves an encrypted file that no player opens.
fn declares_drm(manifest: &str) -> bool {
    (manifest.contains("<MPD") && manifest.contains("ContentProtection"))
        || (manifest.contains("<SmoothStreamingMedia") && manifest.contains("<Protection"))
}

/// `false` when the manifest is clear or could not be read: the engine then
/// reports its own error.
pub async fn is_drm_protected(source: &str, request: &Request) -> bool {
    let (Some(client), Ok(address)) = (client_for(request), url::Url::parse(source)) else {
        return false;
    };
    match ask(&client, &address, &request.headers, 16 << 20).await {
        Ok(answer) if answer.status < 400 => {
            // Some packagers write UTF-16: dropping the zero bytes is enough to
            // look for ASCII names.
            let text: Vec<u8> = answer.body.into_iter().filter(|byte| *byte != 0).collect();
            declares_drm(&String::from_utf8_lossy(&text))
        }
        _ => false,
    }
}

/// One line per question asked. Hosts are shown; addresses are not.
pub async fn explain(source: &str, request: &Request) -> Vec<String> {
    let mut lines = Vec::new();
    let (Some(client), Ok(mut address)) = (client_for(request), url::Url::parse(source)) else {
        return vec!["check_unavailable".to_owned()];
    };
    let mut piece = None;
    for _ in 0..2 {
        let answer = ask(&client, &address, &request.headers, 4 << 20).await;
        lines.push(format!(
            "{} host={}",
            describe("playlist", &answer),
            address.host_str().unwrap_or("none")
        ));
        let Ok(answer) = answer else { return lines };
        if answer.status >= 400 {
            return lines;
        }
        let text = String::from_utf8_lossy(&answer.body).into_owned();
        if !text.trim_start_matches('\u{feff}').starts_with("#EXTM3U") {
            lines.push("piece: not_an_hls_playlist".to_owned());
            return lines;
        }
        match next_address(&text, &answer.url) {
            Some((true, variant)) => address = variant,
            Some((false, first)) => {
                address = answer.url;
                piece = Some(first);
                break;
            }
            None => break,
        }
    }
    let Some(piece) = piece else {
        lines.push("piece: not_found_in_playlist".to_owned());
        return lines;
    };
    let same = ask(&client, &piece, &request.headers, BODY_LIMIT).await;
    lines.push(format!(
        "{} host={} same_host_as_playlist={} has_query={} extension={}",
        describe("piece", &same),
        piece.host_str().unwrap_or("none"),
        piece.host_str() == address.host_str(),
        piece.query().is_some(),
        piece
            .path()
            .rsplit('/')
            .next()
            .and_then(|name| name.rsplit_once('.'))
            .map_or("none", |(_, extension)| extension),
    ));
    if !matches!(&same, Ok(answer) if answer.status >= 400) {
        return lines;
    }
    let mut variants = vec![
        (
            "piece_without_origin",
            piece.clone(),
            request.without(&["origin"]),
        ),
        (
            "piece_without_referer_and_origin",
            piece.clone(),
            request.without(&["origin", "referer"]),
        ),
    ];
    if let (None, Some(query)) = (piece.query(), address.query()) {
        let mut signed = piece.clone();
        signed.set_query(Some(query));
        variants.push(("piece_with_playlist_query", signed, request.headers.clone()));
    }
    for (label, url, headers) in variants {
        let status = match ask(&client, &url, &headers, 1).await {
            Ok(answer) => format!("status={}", answer.status),
            Err(error) => format!("error={error}"),
        };
        lines.push(format!("{label}: {status}"));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    #[test]
    fn the_refused_status_is_read_from_the_engine_output() {
        let text = "WARN : Response status code does not indicate success: 403 (Forbidden).Vid";
        assert_eq!(refused_status(text), Some(403));
        assert_eq!(refused_status("all good"), None);
    }

    #[test]
    fn playlists_lead_to_the_best_variant_and_then_the_first_piece() {
        let base = url::Url::parse("https://a.test/v/master.m3u8?t=1").unwrap();
        let master = "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=100\nlow.m3u8\n#EXT-X-STREAM-INF:RESOLUTION=1x1,BANDWIDTH=900\nhigh.m3u8\n";
        let (is_variant, url) = next_address(master, &base).unwrap();
        assert!(is_variant);
        assert_eq!(url.as_str(), "https://a.test/v/high.m3u8");
        let media = "#EXTM3U\n#EXTINF:4,\nhttps://b.test/1.ts\n#EXTINF:4,\n2.ts\n";
        let (is_variant, url) = next_address(media, &base).unwrap();
        assert!(!is_variant);
        assert_eq!(url.as_str(), "https://b.test/1.ts");
    }

    #[test]
    fn protected_manifests_are_recognised() {
        assert!(declares_drm(
            "<MPD><Period><ContentProtection schemeIdUri=\"urn:mpeg:dash:mp4protection:2011\"/>"
        ));
        assert!(declares_drm(
            "<SmoothStreamingMedia><Protection><ProtectionHeader>"
        ));
        assert!(!declares_drm("<MPD><Period><AdaptationSet/>"));
        assert!(!declares_drm("<SmoothStreamingMedia><StreamIndex/>"));
        assert!(!declares_drm("#EXTM3U ContentProtection"));
    }

    #[test]
    fn error_pages_lose_signed_addresses_and_ips() {
        let text =
            readable_body(b"<p>Denied\n for 203.0.113.9, https://a.test/x.ts?t=SECRET&i=1</p>");
        assert!(text.contains("Denied for <ip>,"), "{text}");
        assert!(
            !text.contains("SECRET") && !text.contains("203.0"),
            "{text}"
        );
        assert_eq!(readable_body(&[0, 200, 0, 201]), "<binary>");
    }

    #[test]
    fn a_refused_piece_is_explained_with_the_engine_headers() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let mut buffer = [0_u8; 4096];
                let read = stream.read(&mut buffer).unwrap_or(0);
                let request = String::from_utf8_lossy(&buffer[..read]).to_ascii_lowercase();
                let (status, body) = if request.starts_with("get /index.m3u8") {
                    ("200 OK", "#EXTM3U\n#EXTINF:4,\nseg-1.ts\n")
                } else if request.starts_with("get /drm.mpd") {
                    ("200 OK", "<MPD><ContentProtection/></MPD>")
                } else if request.starts_with("get /clear.mpd") {
                    ("200 OK", "<MPD><Period/></MPD>")
                } else if request.starts_with("get /seg-1.ts?t=secret") {
                    ("200 OK", "x")
                } else {
                    ("403 Forbidden", "token missing")
                };
                let _ = stream.write_all(format!("HTTP/1.1 {status}\r\nServer: lab\r\nSet-Cookie: id=HIDDEN\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
            }
        });
        let mut command = std::process::Command::new("engine");
        command.args([
            "-H",
            "Referer: https://player.test/",
            "-H",
            "Origin: https://player.test",
        ]);
        let request = Request::from_command(&command);
        assert_eq!(request.headers[0].1, "https://player.test/");
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let lines = runtime.block_on(explain(
            &format!("http://{address}/index.m3u8?t=secret"),
            &request,
        ));
        for (name, expected) in [("drm.mpd", true), ("clear.mpd", false), ("gone.mpd", false)] {
            let source = format!("http://{address}/{name}");
            assert_eq!(
                runtime.block_on(is_drm_protected(&source, &request)),
                expected,
                "{name}"
            );
        }
        let xml = runtime.block_on(explain(&format!("http://{address}/clear.mpd"), &request));
        assert_eq!(xml.last().unwrap(), "piece: not_an_hls_playlist");
        let all = lines.join("\n");
        assert!(lines[0].starts_with("playlist: status=200"), "{all}");
        assert!(
            lines[1].starts_with("piece: status=403 headers=[server=lab"),
            "{all}"
        );
        assert!(
            all.contains("token missing") && all.contains("has_query=false"),
            "{all}"
        );
        assert!(all.contains("piece_without_origin: status=403"), "{all}");
        assert!(
            all.contains("piece_with_playlist_query: status=200"),
            "{all}"
        );
        assert!(!all.contains("secret") && !all.contains("HIDDEN"), "{all}");
    }
}
