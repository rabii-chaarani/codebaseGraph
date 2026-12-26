use super::*;
pub(super) fn lookup(
    adapter: &str,
    existing: &str,
    server_name: &str,
) -> Result<Option<String>, String> {
    let http_url = match adapter {
        "codex" => {
            find_toml_block(existing, server_name).and_then(|block| parse_toml_http_url(&block))
        }
        "hermes" => parse_hermes_endpoint_entries(existing)?
            .0
            .get(server_name)
            .and_then(|entry| match entry {
                ManagedHermesEndpoint::Http { url } => Some(url.clone()),
                ManagedHermesEndpoint::Stdio(_) => None,
            }),
        "claude" | "claude-project" | "lmstudio" | "github-copilot" | "openclaw" | "generic" => {
            lookup::url(adapter, existing, server_name)?
        }
        other => return Err(format!("Unsupported MCP client adapter: {other}")),
    };
    Ok(http_url)
}
