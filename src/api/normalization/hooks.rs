use super::*;
pub(super) fn normalize_agent_hooks_selection(value: &str) -> String {
    let normalized = value.trim().to_ascii_lowercase();
    if normalized.is_empty() {
        "auto".to_string()
    } else {
        normalized
    }
}

pub(super) fn validate_agent_hooks_selection(value: &str) -> Result<(), ApiError> {
    if matches!(
        value,
        "auto" | "none" | "codex" | "claude" | "github-copilot" | "all"
    ) {
        Ok(())
    } else {
        Err(ApiError::new(
            "invalid_agent_hooks",
            "agent_hooks must be auto, none, codex, claude, github-copilot, or all",
        ))
    }
}
