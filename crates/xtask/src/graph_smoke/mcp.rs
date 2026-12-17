mod output;
pub(crate) use output::validate_mcp_smoke_output;
mod envelope;
mod notification;
mod response;
mod result;
use serde_json::Value;
pub(super) fn validate(stdout: &str, stderr: &[u8]) -> Result<(), String> {
    let mut seen_ids = Vec::new();
    for (index, line) in stdout.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let message = envelope::parse(line, index, stdout, stderr)?;
        if let Some(id) = message.get("id") {
            response::check(id, &message, &mut seen_ids)?;
        } else {
            notification::check(&message, index)?;
        }
    }
    if !seen_ids.contains(&Value::from(1)) {
        return Err(format!(
            "MCP stdio smoke did not receive initialize response id 1; stdout: {stdout:?}; stderr: {}",
            String::from_utf8_lossy(stderr)
        ));
    }
    if !seen_ids.contains(&Value::from(2)) {
        return Err(format!(
            "MCP stdio smoke did not receive tools/list response id 2; stdout: {stdout:?}; stderr: {}",
            String::from_utf8_lossy(stderr)
        ));
    }
    Ok(())
}
