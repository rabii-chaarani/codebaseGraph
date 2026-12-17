use super::*;
pub(super) fn patch(
    descriptor: &McpServerDescriptor,
    url: &str,
    headers: &BTreeMap<String, String>,
) -> Result<String, String> {
    let mut lines = vec![
        format!("[mcp_servers.{}]", descriptor.name),
        format!(
            "url = {}",
            serde_json::to_string(url).map_err(|error| error.to_string())?
        ),
        format!("startup_timeout_sec = {}", descriptor.timeout),
    ];
    if !headers.is_empty() {
        lines.push(format!(
            "http_headers = {}",
            serde_json::to_string(headers).map_err(|error| error.to_string())?
        ));
    }
    Ok(lines.join("\n") + "\n")
}
