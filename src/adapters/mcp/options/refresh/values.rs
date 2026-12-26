use super::*;
pub(super) fn parse_refresh_policy(value: &str) -> Result<GraphRefreshPolicy, String> {
    match value {
        "off" => Ok(GraphRefreshPolicy::Off),
        "leader" => Ok(GraphRefreshPolicy::Leader),
        _ => Err("--refresh-policy must be off or leader".to_string()),
    }
}

pub(super) fn parse_refresh_backend(value: &str) -> Result<GraphRefreshBackend, String> {
    match value {
        "auto" => Ok(GraphRefreshBackend::Auto),
        "native" => Ok(GraphRefreshBackend::Native),
        "poll" => Ok(GraphRefreshBackend::Poll),
        _ => Err("--refresh-backend must be auto, native, or poll".to_string()),
    }
}
