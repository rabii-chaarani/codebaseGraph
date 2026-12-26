use super::*;
pub(in crate::api::lifecycle::mcp) fn inspect_client_endpoint_registration(
    adapter: &str,
    existing: &str,
    server_name: &str,
) -> Result<Option<McpServerRegistration>, String> {
    let http_url = urls::lookup(adapter, existing, server_name)?;
    if let Some(url) = http_url {
        return Ok(Some(McpServerRegistration {
            command: String::new(),
            args: Vec::new(),
            url: Some(url),
            transport: "streamable_http".to_string(),
        }));
    }
    inspect_client_registration(adapter, existing, server_name).map(|entry| {
        entry.map(|entry| McpServerRegistration {
            command: entry.command,
            args: entry.args,
            url: None,
            transport: "stdio".to_string(),
        })
    })
}
