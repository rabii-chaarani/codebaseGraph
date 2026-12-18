pub(super) fn hooks(args: &[String], index: usize) -> Result<String, String> {
    let value = args.get(index + 1).ok_or_else(|| {
        "--agent-hooks requires auto, none, codex, claude, github-copilot, or all".to_string()
    })?;
    if !matches!(
        value.as_str(),
        "auto" | "none" | "codex" | "claude" | "github-copilot" | "all"
    ) {
        return Err(
            "--agent-hooks must be auto, none, codex, claude, github-copilot, or all".to_string(),
        );
    }
    Ok(value.clone())
}
pub(super) fn instructions(args: &[String], index: usize) -> Result<String, String> {
    let value = args.get(index + 1).ok_or_else(|| {
        "--instructions-target requires auto, agents, claude, or skip".to_string()
    })?;
    if !matches!(value.as_str(), "auto" | "agents" | "claude" | "skip") {
        return Err("--instructions-target must be auto, agents, claude, or skip".to_string());
    }
    Ok(value.clone())
}
