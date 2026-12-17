use super::*;
pub(super) fn publish(
    execution: StorageExecution,
    response: &mut NativeSyntaxMaterializationResponse,
) -> Result<(), String> {
    match execution {
        StorageExecution::Direct {
            db_path,
            manifest_path,
            artifact_root,
            session,
            workspace,
            ..
        } => publish_direct(
            db_path,
            manifest_path,
            artifact_root,
            session,
            workspace,
            response,
        ),
        StorageExecution::Managed {
            artifact_root,
            session,
            store,
            ..
        } => publish_managed(artifact_root, session, store, response),
    }
}
