use super::*;
pub(super) fn changed(source_root: &Path, options: &MaterializeOptions) -> Vec<String> {
    let base = options.git_base.as_deref().unwrap_or("HEAD");
    let mut paths = paths(
        source_root,
        &["diff", "--name-only", "--diff-filter=ACMRTD", base, "--"],
    )
    .unwrap_or_default();
    if let Ok(untracked) = self::paths(source_root, &["ls-files", "--others", "--exclude-standard"])
    {
        paths.extend(untracked);
    }
    paths
}
pub(super) fn paths(source_root: &Path, args: &[&str]) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(source_root)
        .output()
        .map_err(|error| format!("failed to run git {}: {error}", args.join(" ")))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.replace('\\', "/"))
        .collect())
}
