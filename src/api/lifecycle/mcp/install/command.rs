use super::*;
pub(in crate::api::lifecycle) fn native_client_command(
    client: &str,
    descriptor: &McpServerDescriptor,
    scope: &str,
) -> Option<Vec<String>> {
    match client {
        "codex" => Some(native_stdio_command(
            vec![
                "codex".into(),
                "mcp".into(),
                "add".into(),
                descriptor.name.clone(),
                "--".into(),
            ],
            descriptor,
        )),
        "claude" | "claude-project" => Some(claude(client, scope, descriptor)),
        "openclaw" => Some(vec![
            "openclaw".to_string(),
            "mcp".to_string(),
            "set".to_string(),
            descriptor.name.clone(),
            serde_json::to_string(&descriptor.stdio_entry(true, false)).ok()?,
        ]),
        _ => None,
    }
}
pub(super) fn claude(client: &str, scope: &str, descriptor: &McpServerDescriptor) -> Vec<String> {
    native_stdio_command(
        vec![
            "claude".to_string(),
            "mcp".to_string(),
            "add".to_string(),
            "--transport".to_string(),
            "stdio".to_string(),
            "--scope".to_string(),
            install_scope(client, scope),
            descriptor.name.clone(),
            "--".to_string(),
        ],
        descriptor,
    )
}
fn native_stdio_command(mut command: Vec<String>, descriptor: &McpServerDescriptor) -> Vec<String> {
    command.push(descriptor.command.clone());
    command.extend(descriptor.args.iter().cloned());
    command
}
