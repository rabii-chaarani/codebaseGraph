use super::*;
pub(in crate::api::materialization) fn acknowledge_refresh_noop(
    execution: StorageExecution,
    identity: Option<&RepositoryIdentity>,
    response: &mut NativeSyntaxMaterializationResponse,
) -> Result<(), String> {
    if let Some(identity) = identity {
        if let Err(error) = identity.validate() {
            return Err(execution.abort_with_cleanup(format!(
                "materialization repository identity changed before refresh acknowledgement: {error}"
            )));
        }
    }
    response.storage_format = execution.storage_format().to_string();
    response.active_generation = execution.active_generation();
    execution.finish_without_publish()
}

pub(in crate::api::materialization) fn refresh_plan_is_current(
    response: &NativeSyntaxMaterializationResponse,
) -> bool {
    !response.diff.force_rebuild
        && response.diff.added.is_empty()
        && response.diff.modified.is_empty()
        && response.diff.deleted.is_empty()
}
