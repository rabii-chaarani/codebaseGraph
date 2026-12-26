use super::{Path, PathBuf};

pub(super) fn user_config_path(adapter: &str, home: PathBuf) -> PathBuf {
    const CONFIG_FILES: &[(&str, &str)] = &[
        ("codex", ".codex/config.toml"),
        ("claude", ".claude.json"),
        ("lmstudio", ".lmstudio/mcp.json"),
        ("hermes", ".hermes/config.yaml"),
        ("openclaw", ".openclaw/mcp.json5"),
    ];
    // Generic and unrecognized adapters retain the legacy shared-config fallback.
    let filename = CONFIG_FILES
        .iter()
        .find(|(name, _)| *name == adapter)
        .map_or(".config/mcp/mcp.json", |(_, file)| *file);
    home.join(filename)
}

pub(super) fn repository_config_path(
    adapter: &str,
    scope: &str,
    repo_root: &Path,
) -> Option<PathBuf> {
    match adapter {
        "codex" if scope != "user" => Some(repo_root.join(".codex/config.toml")),
        "claude" | "generic" if scope == "project" => Some(repo_root.join(".mcp.json")),
        "claude-project" => Some(repo_root.join(".mcp.json")),
        "github-copilot" => Some(repo_root.join(".vscode/mcp.json")),
        _ => None,
    }
}
