use super::*;
pub(super) fn api_for_mcp_bundle(
    bundle: &Path,
) -> Result<OkfWikiApi<LocalWikiService>, TransportError> {
    let loaded = load_bundle(bundle)
        .map_err(|_| TransportError::new("bundle_not_found", "bundle could not be loaded"))?;
    let bundle_root = bundle
        .canonicalize()
        .map_err(|_| TransportError::new("bundle_not_found", "bundle could not be loaded"))?;
    let repository_root = bundle_root
        .parent()
        .ok_or_else(|| TransportError::new("invalid_request", "bundle must have a parent"))?
        .to_path_buf();
    let config = authoring_config(loaded.id, &bundle_root, repository_root);
    let authoring =
        AuthoringService::new(config, ConformanceAuthoringValidator, NoopRefreshNotifier).map_err(
            |_| {
                TransportError::new(
                    "invalid_request",
                    "bundle authoring could not be configured",
                )
            },
        )?;
    Ok(LocalWikiService::new(vec![bundle_root])
        .with_authoring(authoring)
        .into_api())
}
pub(super) fn authoring_config(
    id: String,
    bundle_root: &Path,
    repository_root: PathBuf,
) -> AuthoringConfig {
    AuthoringConfig {
        repositories: vec![RepositoryRoot {
            id: "repository".to_string(),
            root_path: repository_root,
        }],
        bundles: vec![BundleRoot {
            id,
            repository_id: "repository".to_string(),
            root_path: bundle_root.to_owned(),
        }],
    }
}
