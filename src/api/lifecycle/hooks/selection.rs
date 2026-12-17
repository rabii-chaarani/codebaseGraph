pub(super) fn installed(selection: &str, mcp_client: &str) -> Vec<&'static str> {
    let target = match (selection, mcp_client) {
        ("auto", "claude-project") => "claude",
        ("auto", other) => other,
        _ => selection,
    };
    match target {
        "all" => vec!["codex", "claude", "github-copilot"],
        "codex" => vec!["codex"],
        "claude" => vec!["claude"],
        "github-copilot" => vec!["github-copilot"],
        _ => Vec::new(),
    }
}
