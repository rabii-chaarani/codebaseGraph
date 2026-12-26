use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;
pub(super) fn wiki_http_get(address: &str, path: &str) -> Result<String, String> {
    let mut stream = TcpStream::connect(address)
        .map_err(|error| format!("failed to connect to wiki preview: {error}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|error| error.to_string())?;
    stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .map_err(|error| error.to_string())?;
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
    )
    .map_err(|error| error.to_string())?;
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .map_err(|error| error.to_string())?;
    Ok(response)
}

pub(super) fn probe(address: &str) -> Result<(), String> {
    for path in ["/healthz", "/", "/assets/wiki.css"] {
        let response = wiki_http_get(address, path)?;
        if !response.starts_with("HTTP/1.1 200") {
            return Err(format!(
                "wiki preview returned a non-success response for {path}: {}",
                response.lines().next().unwrap_or_default()
            ));
        }
    }
    Ok(())
}
