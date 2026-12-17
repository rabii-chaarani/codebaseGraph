use super::{super::DAEMON_HEALTH_PATH, transport};
pub(crate) fn probe_daemon_endpoint(endpoint: &str) -> Result<serde_json::Value, String> {
    let port = endpoint_port(endpoint).ok_or_else(|| "invalid daemon endpoint URL".to_string())?;
    transport::http_json_request(port, "GET", DAEMON_HEALTH_PATH, &[], None)
}

pub(in crate::adapters::mcp::daemon) fn endpoint_port(endpoint: &str) -> Option<u16> {
    let authority = endpoint.strip_prefix("http://127.0.0.1:")?;
    authority.split('/').next()?.parse::<u16>().ok()
}
pub(super) fn verified(
    endpoint: &str,
    expected: Option<&str>,
) -> Result<(u16, serde_json::Value), String> {
    let port = endpoint_port(endpoint).ok_or_else(|| "invalid daemon endpoint URL".to_string())?;
    let health = transport::http_json_request(port, "GET", DAEMON_HEALTH_PATH, &[], None)?;
    super::repository::check(&health, expected)?;
    Ok((port, health))
}
