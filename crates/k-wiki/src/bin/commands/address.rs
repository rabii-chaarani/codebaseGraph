use super::*;
pub(super) fn preview_output_root(bundle: &Path) -> PathBuf {
    bundle
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(".kwiki")
        .join("site")
}

pub(super) fn socket_address(
    options: &http::HttpServeOptions,
) -> Result<SocketAddr, TransportError> {
    let address = match options.host.as_str() {
        "localhost" | "127.0.0.1" => SocketAddr::from(([127, 0, 0, 1], options.port)),
        "::1" => SocketAddr::from(([0, 0, 0, 0, 0, 0, 0, 1], options.port)),
        _ => {
            return Err(TransportError::new(
                "invalid_request",
                "remote binding is disabled",
            ))
        }
    };
    Ok(address)
}
