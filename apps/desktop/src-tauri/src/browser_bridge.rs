use super::*;

pub(super) fn bridge_origin(headers: &str) -> Option<&str> {
    headers.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        if name.eq_ignore_ascii_case("origin") {
            let value = value.trim();
            (value.starts_with("chrome-extension://")
                || value.starts_with("moz-extension://")
                || value == "null")
                .then_some(value)
        } else {
            None
        }
    })
}

/// Compares two secrets without stopping at the first differing byte, so the
/// time taken does not reveal how much of a guessed token was right.
pub(super) fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    left.iter()
        .zip(right)
        .fold(0_u8, |difference, (a, b)| difference | (a ^ b))
        == 0
}

pub(super) fn bridge_authorized(headers: &str, expected: &str) -> bool {
    if expected.is_empty() {
        return false;
    }
    headers.lines().any(|line| {
        line.split_once(':').is_some_and(|(name, value)| {
            name.eq_ignore_ascii_case("authorization")
                && value
                    .trim()
                    .strip_prefix("Bearer ")
                    .is_some_and(|token| constant_time_eq(token.as_bytes(), expected.as_bytes()))
        })
    })
}

pub(super) fn has_content_length(headers: &str) -> bool {
    headers.lines().any(|line| {
        line.split_once(':').is_some_and(|(name, value)| {
            name.eq_ignore_ascii_case("content-length") && value.trim().parse::<usize>().is_ok()
        })
    })
}

pub(super) fn bridge_content_length(headers: &str) -> usize {
    headers
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse::<usize>().ok())
                .flatten()
        })
        .unwrap_or(0)
}

pub(super) fn read_bridge_request(stream: &mut TcpStream) -> Option<Vec<u8>> {
    // Authenticated media requests may include a bounded thumbnail. Keep a
    // defensive ceiling while allowing the extension's portable preview image.
    const MAX_REQUEST_SIZE: usize = 786_432;
    // The per-read timeout alone let a client trickle one byte every few
    // seconds and hold a connection slot forever (before any authentication),
    // so the whole request must arrive within one overall deadline.
    const REQUEST_DEADLINE: Duration = Duration::from_secs(10);
    const READ_SLICE: Duration = Duration::from_secs(3);
    let deadline = Instant::now() + REQUEST_DEADLINE;
    let mut request = Vec::with_capacity(8_192);
    let mut chunk = [0_u8; 8_192];
    loop {
        let remaining = deadline.checked_duration_since(Instant::now())?;
        stream
            .set_read_timeout(Some(
                remaining.min(READ_SLICE).max(Duration::from_millis(50)),
            ))
            .ok()?;
        let count = stream.read(&mut chunk).ok()?;
        if count == 0 {
            break;
        }
        request.extend_from_slice(&chunk[..count]);
        if request.len() > MAX_REQUEST_SIZE {
            return None;
        }
        if let Some(header_end) = request.windows(4).position(|value| value == b"\r\n\r\n") {
            let body_start = header_end + 4;
            let headers = String::from_utf8_lossy(&request[..header_end]);
            if request.len() >= body_start.saturating_add(bridge_content_length(&headers)) {
                break;
            }
        }
    }
    (!request.is_empty()).then_some(request)
}

pub(super) fn bridge_response<S: Write>(
    stream: &mut S,
    status: &str,
    origin: Option<&str>,
    body: &str,
) {
    let cors = origin
        .map(|value| format!("Access-Control-Allow-Origin: {value}\r\nVary: Origin\r\n"))
        .unwrap_or_else(|| "Access-Control-Allow-Origin: *\r\n".to_owned());
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\n{cors}Access-Control-Allow-Headers: Authorization, Content-Type\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
}
