pub(in crate::adapters::cli) fn descriptor_command(
    descriptor: &serde_json::Value,
) -> Option<Vec<String>> {
    let mut command = vec![descriptor.get("command")?.as_str()?.to_string()];
    command.extend(
        descriptor
            .get("args")?
            .as_array()?
            .iter()
            .map(|value| value.as_str().map(str::to_string))
            .collect::<Option<Vec<_>>>()?,
    );
    Some(command)
}

pub(in crate::adapters::cli) fn visibility_command(client: &str) -> Option<Vec<String>> {
    match client {
        "codex" => Some(vec![
            "codex".to_string(),
            "mcp".to_string(),
            "list".to_string(),
        ]),
        "claude" | "claude-project" => Some(vec![
            "claude".to_string(),
            "mcp".to_string(),
            "list".to_string(),
        ]),
        "openclaw" => Some(vec![
            "openclaw".to_string(),
            "mcp".to_string(),
            "list".to_string(),
        ]),
        _ => None,
    }
}
