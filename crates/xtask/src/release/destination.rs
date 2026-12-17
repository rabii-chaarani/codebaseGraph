use std::path::{Path, PathBuf};

pub(super) fn report_path_outside_source(
    source_dir: &Path,
    output: &Path,
) -> Result<PathBuf, String> {
    let parent = output
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent = std::fs::canonicalize(parent)
        .map_err(|error| format!("could not resolve preflight report directory: {error}"))?;
    let file_name = output
        .file_name()
        .ok_or_else(|| "preflight report path must name a file".to_string())?;
    let resolved = parent.join(file_name);
    let source = std::fs::canonicalize(source_dir)
        .map_err(|error| format!("could not resolve selected source directory: {error}"))?;
    if resolved == source || resolved.starts_with(&source) {
        return Err("preflight report must be outside selected source".to_string());
    }
    if std::fs::symlink_metadata(&resolved).is_ok() {
        return Err("preflight output path must not already exist".to_string());
    }
    Ok(resolved)
}
