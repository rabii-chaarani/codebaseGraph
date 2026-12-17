use super::*;
impl RepositoryIdentity {
    pub(super) fn capture_bound(selector: &RepoSelector) -> Result<Self, String> {
        let repo_root = selector
            .repo_root
            .clone()
            .ok_or_else(|| "repository selector did not resolve a repository root".to_string())?;
        let config_path = selector.config_path.clone();
        let config = load(config_path.as_deref())?;
        let storage_root = storage::root(&repo_root, config_path.as_deref(), config.as_ref());
        let database = config.as_ref().and_then(|v| v.database_path.as_deref());
        let manifest = config.as_ref().and_then(|v| v.manifest_path.as_deref());
        let direct_db_path = direct(
            selector.db_path.as_deref().or(database),
            config_path.as_deref(),
        );
        let direct_manifest_path = direct(
            selector.manifest_path.as_deref().or(manifest),
            config_path.as_deref(),
        );
        Ok(Self {
            repo_root,
            config_path,
            storage_root: storage_root.map(canonical).transpose()?,
            direct_db_path,
            direct_manifest_path,
            explicit_db_path: selector.db_path.is_some(),
            explicit_manifest_path: selector.manifest_path.is_some(),
        })
    }
}
fn direct(path: Option<&Path>, config_path: Option<&Path>) -> Option<PathBuf> {
    path.map(|path| {
        config_path
            .map(|conf| resolve_config_path(path, conf))
            .unwrap_or_else(|| path.to_path_buf())
    })
}
fn load(
    path: Option<&Path>,
) -> Result<Option<crate::api::context::config::GraphInstallConfig>, String> {
    path.map(read_install_config).transpose()
}
fn canonical(path: PathBuf) -> Result<PathBuf, String> {
    resolve_identity_path(&path, None)
}
