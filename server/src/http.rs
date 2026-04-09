use crate::config::ServerConfig;
use rouille::{Request, Response};
use std::sync::Arc;

pub fn start_http_server(config: Arc<ServerConfig>) {
    let addr = format!("0.0.0.0:{}", config.http_port);
    println!("[HTTP] Listening on {}", addr);

    rouille::start_server(&addr, move |request| {
        handle_request(request, &config)
    });
}

fn handle_request(request: &Request, config: &ServerConfig) -> Response {
    let url = request.url();

    if url == "/manifest.json" {
        return serve_manifest(config);
    }

    if let Some(relative) = url.strip_prefix("/files/") {
        return serve_file(config, relative);
    }

    Response::empty_404()
}

fn serve_manifest(config: &ServerConfig) -> Response {
    let manifest_path = config.serve_dir.join("manifest.json");

    match std::fs::read(&manifest_path) {
        Ok(data) => Response::from_data("application/json", data),
        Err(e) => {
            eprintln!("[HTTP] Failed to read manifest: {e}");
            Response::text(format!("Failed to read manifest: {e}")).with_status_code(500)
        }
    }
}

fn serve_file(config: &ServerConfig, relative_path: &str) -> Response {
    // Decode percent-encoded path components
    let decoded = match urlencoding_decode(relative_path) {
        Some(d) => d,
        None => return Response::text("Invalid path encoding").with_status_code(400),
    };

    let requested = config.serve_dir.join(&decoded);

    // Path traversal protection: canonicalize and verify prefix
    let canonical_serve = match std::fs::canonicalize(&config.serve_dir) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("[HTTP] Cannot canonicalize serve_dir: {e}");
            return Response::text("Internal error").with_status_code(500);
        }
    };

    let canonical_requested = match std::fs::canonicalize(&requested) {
        Ok(p) => p,
        Err(_) => {
            return Response::empty_404();
        }
    };

    if !canonical_requested.starts_with(&canonical_serve) {
        eprintln!(
            "[HTTP] Path traversal blocked: {}",
            canonical_requested.display()
        );
        return Response::text("Forbidden").with_status_code(403);
    }

    match std::fs::File::open(&canonical_requested) {
        Ok(file) => Response::from_file("application/octet-stream", file),
        Err(_) => Response::empty_404(),
    }
}

/// Simple percent-decoding: decode `%XX` sequences in a path string.
fn urlencoding_decode(input: &str) -> Option<String> {
    let mut result = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return None;
            }
            let hi = hex_digit(bytes[i + 1])?;
            let lo = hex_digit(bytes[i + 2])?;
            result.push(hi << 4 | lo);
            i += 3;
        } else {
            result.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(result).ok()
}

fn hex_digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
