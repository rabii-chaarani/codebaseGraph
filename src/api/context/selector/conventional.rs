use super::*;
pub(super) fn conventional_config_repository(
    config_path: &Path,
) -> Option<Result<PathBuf, String>> {
    let state_dir = config_path.parent()?;
    if state_dir.file_name()?.to_str()? != ".codebaseGraph" {
        return None;
    }
    Some(canonical_repository_path(state_dir.parent()?))
}
