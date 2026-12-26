use super::*;
pub(in crate::api::materialization) fn capture_materialization_identity(
    options: &MaterializeOptions,
) -> Result<Option<RepositoryIdentity>, String> {
    // A standalone native request has always been allowed to choose its own
    // source root while the caller supplies only direct output paths. There is
    // no caller-bound repository tuple to validate in that mode.
    if options.native_request_unbound && options.storage_root.is_none() {
        return Ok(None);
    }
    RepositoryIdentity::capture(&options.selector())
        .map(Some)
        .map_err(|error| format!("failed to capture materialization repository identity: {error}"))
}

pub(in crate::api::materialization) fn validate_native_request_identity(
    identity: Option<&RepositoryIdentity>,
    request_source_root: &str,
) -> Result<(), String> {
    let Some(identity) = identity else {
        return Ok(());
    };
    let request_root = resolve_materialization_path(Path::new(request_source_root))?;
    if request_root == identity.repo_root {
        return Ok(());
    }
    Err(format!(
        "materialization source root {} does not match selected repository root {}",
        request_root.display(),
        identity.repo_root.display()
    ))
}
