use super::*;
pub(super) fn hooks(value: &str) -> Result<String, String> {
    if !matches!(
        value,
        "auto" | "none" | "codex" | "claude" | "github-copilot" | "all"
    ) {
        return Err(
            "--agent-hooks must be auto, none, codex, claude, github-copilot, or all".to_string(),
        );
    }
    Ok(value.to_string())
}
pub(super) fn port(value: &str) -> Result<u16, String> {
    let port = value
        .parse::<u16>()
        .map_err(|_| "--mcp-daemon-port must be between 1 and 65535".to_string())?;
    if port == 0 {
        return Err("--mcp-daemon-port must be between 1 and 65535".to_string());
    }
    Ok(port)
}
impl McpInstallOptions {
    pub(super) fn apply_format(&mut self, value: &str) -> Result<(), String> {
        if value != "json" && value != "block" {
            return Err("--format must be json or block".to_string());
        }
        self.json = value == "json";
        Ok(())
    }
}
