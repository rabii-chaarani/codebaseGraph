use super::*;
pub(super) fn request(
    options: &MaterializeOptions,
    request: &mut NativeSyntaxMaterializationRequest,
    identity: Option<&RepositoryIdentity>,
) -> Result<StorageExecution, String> {
    let execution = prepare_storage_execution(options)?;
    request.db_path = execution.request_db_path().to_string_lossy().into_owned();
    request.staging_dir = execution.staging_root().to_string_lossy().into_owned();
    request.previous_manifest = execution.previous_manifest().clone();
    request.artifact_root = execution.artifact_root().to_string_lossy().into_owned();
    request.manifest_schema_version = MATERIALIZATION_MANIFEST_SCHEMA_VERSION;
    if let Some(identity) = identity {
        if let Err(error) = identity.validate() {
            return Err(execution.abort_with_cleanup(format!(
                "materialization repository identity changed before execution: {error}"
            )));
        }
    }
    Ok(execution)
}
