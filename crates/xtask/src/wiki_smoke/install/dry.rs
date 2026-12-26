mod location;
use super::*;
mod target;
pub(super) fn check(
    executable: &Path,
    repo_root: &Path,
    current_dir: &Path,
    environment: &[(&str, &str)],
) -> Result<std::path::PathBuf, String> {
    let output = run_capture_in_with_env(
        executable,
        [
            "mcp",
            "install",
            "--client",
            "codex",
            "--scope",
            "project",
            "--repo-root",
            repo_root.to_str().ok_or("invalid repo root path")?,
            "--dry-run",
            "--verify",
        ],
        current_dir,
        environment,
    )?;
    let stdout = String::from_utf8(output.stdout).map_err(|error| error.to_string())?;
    let payload: Value = serde_json::from_str(stdout.trim()).map_err(|error| {
        format!("dry-run MCP install did not return valid JSON: {error}; stdout: {stdout}")
    })?;
    target::verify(&payload)?;
    location::validate_path(&payload, repo_root)
}
