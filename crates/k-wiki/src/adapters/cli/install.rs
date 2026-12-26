use super::*;
pub(super) fn parse_mcp(args: &[String]) -> Result<CliAction, String> {
    match args.get(1).map(String::as_str) {
        Some("install") => parse_mcp_install(&args[2..]),
        _ => Err(format!("usage: k-wiki mcp [bundle]\n\n{HELP_TEXT}")),
    }
}

pub(super) fn parse_mcp_install(args: &[String]) -> Result<CliAction, String> {
    let mut flags = flags::parse(args)?;
    let client = flags.values.remove("--client");
    let scope = flags
        .values
        .remove("--scope")
        .unwrap_or_else(|| "local".into());
    let name = flags.values.remove("--name");
    let client_config_path = flags
        .values
        .remove("--client-config-path")
        .map(PathBuf::from);
    let repo_root = flags.values.remove("--repo-root").map(PathBuf::from);
    let dry_run = flags.dry_run;
    let verify = flags.verify;
    let client = client.ok_or_else(|| format!("--client is required\n\n{HELP_TEXT}"))?;
    validate(&client, &scope)?;
    Ok(CliAction::Request(CliRequest::InstallMcp {
        request: McpInstallRequest {
            client,
            scope,
            name,
            client_config_path,
            repo_root,
            dry_run,
            verify,
        },
    }))
}
fn validate(client: &str, scope: &str) -> Result<(), String> {
    let normalized_client = client.trim().to_ascii_lowercase();
    if normalized_client != "all"
        && !codebase_graph::api::supported_mcp_clients().contains(&normalized_client.as_str())
    {
        return Err(format!("unsupported MCP client: {client}"));
    }
    if !matches!(
        scope.trim().to_ascii_lowercase().as_str(),
        "local" | "user" | "project"
    ) {
        return Err("MCP install scope must be local, user, or project".to_string());
    }
    Ok(())
}
mod flags;
