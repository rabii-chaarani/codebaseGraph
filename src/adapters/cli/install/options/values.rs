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
impl McpInstallOptions {
    pub(super) fn apply_format(&mut self, value: &str) -> Result<(), String> {
        if value != "json" && value != "block" {
            return Err("--format must be json or block".to_string());
        }
        self.json = value == "json";
        Ok(())
    }
}
