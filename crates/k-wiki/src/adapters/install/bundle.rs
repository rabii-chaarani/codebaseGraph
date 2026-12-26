use super::*;
pub(super) fn prepare(
    repository_root: &Path,
    bundle_root: &Path,
    bundle_already_exists: bool,
) -> Result<(), String> {
    if bundle_already_exists {
        if !bundle_root.is_dir() || !bundle_root.join("index.md").is_file() {
            return Err(
                "the default knowledge bundle already exists but is not a usable OKF bundle"
                    .to_string(),
            );
        }
    } else {
        create(repository_root)?;
    }
    Ok(())
}
fn create(repository_root: &Path) -> Result<(), String> {
    let authoring = AuthoringService::new(
        AuthoringConfig {
            repositories: vec![RepositoryRoot {
                id: "repository".to_string(),
                root_path: repository_root.to_owned(),
            }],
            bundles: Vec::new(),
        },
        ConformanceAuthoringValidator,
        NoopRefreshNotifier,
    )
    .map_err(|_| "the repository could not be prepared for wiki authoring".to_string())?;
    authoring
        .create_bundle(CreateBundleRequest {
            bundle_id: DEFAULT_BUNDLE_ID.to_string(),
            repository_id: "repository".to_string(),
            bundle_path: DEFAULT_BUNDLE_PATH.to_string(),
            okf_version: "0.1".to_string(),
            title: Some("Repository Knowledge".to_string()),
            body_markdown: Some(
                "Add OKF concept pages here to document this repository.\n".to_string(),
            ),
        })
        .map_err(|error| error.to_string())?;
    Ok(())
}
