use super::*;
pub(super) fn resolve_bundles(
    repositories: &BTreeMap<String, ResolvedRepositoryRoot>,
    bundles: Vec<BundleRoot>,
) -> Result<BTreeMap<String, ResolvedBundleRoot>, AuthoringError> {
    let mut resolved = BTreeMap::new();
    for bundle in bundles {
        let root = resolve(repositories, bundle)?;
        resolved.insert(root.id.clone(), root);
    }
    Ok(resolved)
}
fn resolve(
    repositories: &BTreeMap<String, ResolvedRepositoryRoot>,
    bundle: BundleRoot,
) -> Result<ResolvedBundleRoot, AuthoringError> {
    if bundle.id.trim().is_empty() {
        return Err(AuthoringError::invalid_request(
            "bundle id must not be blank",
        ));
    }
    let repository = repositories.get(&bundle.repository_id).ok_or_else(|| {
        AuthoringError::invalid_request(format!(
            "repository `{}` is not configured",
            bundle.repository_id
        ))
    })?;

    let root_path = directory::configured_path(repository, &bundle)?;
    if !root_path.starts_with(&repository.root_path) {
        return Err(AuthoringError::path_outside_repository(&bundle.id));
    }

    let bundle_path = repositories::path_relative_to(&repository.root_path, &root_path)?;
    Ok(ResolvedBundleRoot {
        id: bundle.id,
        repository_id: bundle.repository_id,
        root_path,
        bundle_path,
    })
}
