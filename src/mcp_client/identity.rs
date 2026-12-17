use super::*;
pub(super) fn verify_health_identity(
    endpoint: &str,
    expected_fingerprint: Option<&str>,
    timeout: Duration,
) -> Result<(), String> {
    let health = loopback_http_json_request(
        endpoint,
        "GET",
        "/_codebasegraph/health",
        &[],
        None,
        timeout,
    )?;
    if health.status / 100 != 2
        || health.payload.get("server").and_then(Value::as_str) != Some("codebase-graph")
    {
        return Err("managed MCP daemon health identity is invalid".to_string());
    }
    check_fingerprint(&health.payload, expected_fingerprint)
}
fn check_fingerprint(payload: &Value, expected_fingerprint: Option<&str>) -> Result<(), String> {
    if let Some(expected) = expected_fingerprint {
        if payload
            .get("repository_fingerprint")
            .and_then(Value::as_str)
            != Some(expected)
        {
            return Err(
                "managed MCP daemon repository fingerprint does not match setup config".to_string(),
            );
        }
    }
    Ok(())
}
