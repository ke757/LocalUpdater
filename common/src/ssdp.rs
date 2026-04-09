/// SSDP multicast address (IPv4).
pub const SSDP_MULTICAST_ADDR: &str = "239.255.255.250";

/// SSDP standard port.
pub const SSDP_PORT: u16 = 1900;

/// Custom service type for LocalUpdater.
pub const SERVICE_TYPE: &str = "urn:local-updater:service:file-update:1";

/// Build an SSDP M-SEARCH request datagram.
pub fn build_msearch_request() -> Vec<u8> {
    format!(
        "M-SEARCH * HTTP/1.1\r\n\
         HOST: {SSDP_MULTICAST_ADDR}:{SSDP_PORT}\r\n\
         MAN: \"ssdp:discover\"\r\n\
         MX: 3\r\n\
         ST: {SERVICE_TYPE}\r\n\
         \r\n"
    )
    .into_bytes()
}

/// Build an SSDP M-SEARCH 200 OK response.
///
/// `location` should be the full HTTP base URL, e.g. `http://192.168.1.50:8080`.
pub fn build_msearch_response(location: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 200 OK\r\n\
         LOCATION: {location}\r\n\
         ST: {SERVICE_TYPE}\r\n\
         USN: {SERVICE_TYPE}\r\n\
         \r\n"
    )
    .into_bytes()
}

/// Parse an SSDP response and extract the `LOCATION` header value.
///
/// Returns `None` if the response is not a valid 200 OK or lacks a LOCATION header.
pub fn parse_msearch_response(data: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(data).ok()?;

    if !text.starts_with("HTTP/1.1 200") {
        return None;
    }

    for line in text.lines() {
        // Case-insensitive match for LOCATION header
        let trimmed = line.trim();
        let upper = trimmed.to_uppercase();
        if let Some(pos) = upper.find("LOCATION:") {
            let value = &trimmed[pos + "LOCATION:".len()..];
            return Some(value.trim().to_string());
        }
    }

    None
}

/// Check whether a received UDP datagram is a valid M-SEARCH request
/// targeting our service type.
pub fn is_valid_msearch(data: &[u8]) -> bool {
    let text = match std::str::from_utf8(data) {
        Ok(t) => t,
        Err(_) => return false,
    };

    text.contains("M-SEARCH") && text.contains(SERVICE_TYPE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn msearch_request_is_valid() {
        let req = build_msearch_request();
        assert!(is_valid_msearch(&req));
    }

    #[test]
    fn msearch_response_roundtrip() {
        let location = "http://192.168.1.100:8080";
        let resp = build_msearch_response(location);
        let parsed = parse_msearch_response(&resp);
        assert_eq!(parsed, Some(location.to_string()));
    }

    #[test]
    fn parse_invalid_response_returns_none() {
        assert_eq!(parse_msearch_response(b"garbage data"), None);
    }

    #[test]
    fn random_data_not_valid_msearch() {
        assert!(!is_valid_msearch(b"GET / HTTP/1.1\r\n\r\n"));
    }

    #[test]
    fn wrong_st_not_valid() {
        let data = b"M-SEARCH * HTTP/1.1\r\nST: urn:other:service\r\n\r\n";
        assert!(!is_valid_msearch(data));
    }
}
