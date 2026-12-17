use super::*;
pub(super) fn validate(
    execution: &StorageExecution,
    request: &NativeSyntaxMaterializationRequest,
    response: &NativeSyntaxMaterializationResponse,
    identity: Option<&RepositoryIdentity>,
) -> Result<(), String> {
    let request_db_path = execution.request_db_path();
    let request_manifest_path = execution.request_manifest_path();
    let artifact_root = execution.artifact_root().to_path_buf();
    let manifest = write_manifest(
        &request_manifest_path,
        request,
        &response.materialized_entries,
        response.graph_build_digest.clone(),
        response.search_backend.clone(),
    )?;
    validate_candidate_bundle(
        &request_db_path,
        &request_manifest_path,
        &artifact_root,
        &manifest,
        response,
    )?;
    check_identity(identity)
}
pub(super) fn check_identity(identity: Option<&RepositoryIdentity>) -> Result<(), String> {
    if let Some(identity) = identity {
        identity.validate().map_err(|error| {
            format!("materialization repository identity changed before publication: {error}")
        })?;
    }
    Ok(())
}
