use super::*;
pub(super) fn configured(setup_config: Option<&serde_json::Value>) -> Option<Vec<String>> {
    setup_config
        .and_then(|payload| payload.pointer("/mcp/command"))
        .and_then(serde_json::Value::as_array)
        .and_then(|values| {
            let command: Option<Vec<String>> = values
                .iter()
                .map(|value| value.as_str().map(str::to_string))
                .collect();
            command.filter(|parts| parts.len() >= 5)
        })
}
pub(super) fn resolve(
    setup_config: Option<&serde_json::Value>,
    config_path: &Path,
) -> (String, Vec<String>) {
    if let Some(mut parts) = configured(setup_config) {
        let command = parts.remove(0);
        (command, parts)
    } else {
        (
            server_command(),
            vec![
                "mcp".to_string(),
                "start".to_string(),
                "--config".to_string(),
                config_path.to_string_lossy().to_string(),
            ],
        )
    }
}
