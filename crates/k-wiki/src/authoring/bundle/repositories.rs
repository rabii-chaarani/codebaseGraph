use super::*;
pub(super) fn resolve_repositories(
    repositories: Vec<RepositoryRoot>,
) -> Result<BTreeMap<String, ResolvedRepositoryRoot>, AuthoringError> {
    let mut resolved = BTreeMap::new();
    for repository in repositories {
        if repository.id.trim().is_empty() {
            return Err(AuthoringError::invalid_request(
                "repository id must not be blank",
            ));
        }
        let root_path = canonicalize_existing_directory(
            &repository.root_path,
            repository.root_path.to_string_lossy().as_ref(),
        )?;
        resolved.insert(
            repository.id.clone(),
            ResolvedRepositoryRoot {
                id: repository.id,
                root_path,
            },
        );
    }
    Ok(resolved)
}
pub(super) fn path_relative_to(root: &Path, child: &Path) -> Result<String, AuthoringError> {
    let relative = child.strip_prefix(root).map_err(|_| {
        AuthoringError::invalid_request("configured bundle root is not inside its repository root")
    })?;
    Ok(relative.to_string_lossy().replace('\\', "/"))
}
