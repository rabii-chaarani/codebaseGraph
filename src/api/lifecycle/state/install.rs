use super::*;
pub(in crate::api::lifecycle) fn resolved_install_runtime(
    repo_root: &Path,
) -> Result<RepoRuntime, String> {
    resolve_runtime(&RepoSelector {
        repo_root: Some(repo_root.to_path_buf()),
        config_path: None,
        db_path: None,
        manifest_path: None,
    })
}
