use super::*;
pub(super) fn abort(workspace: RunWorkspace, message: String, cause: String) -> String {
    append_cleanup_error(
        message,
        workspace
            .abort(Some(cause))
            .err()
            .map(|cleanup| cleanup.to_string()),
    )
}
pub(super) fn publish(
    workspace: RunWorkspace,
    session: &mut DirectWriteSession,
) -> Result<RunWorkspace, String> {
    if let Err(error) = workspace.mark_phase(RunPhase::Publishing, None, None) {
        return Err(abort(
            workspace,
            format!("failed to journal direct publication: {error}"),
            error.to_string(),
        ));
    }
    if let Err(error) = session.publish() {
        return Err(abort(
            workspace,
            format!("failed to publish direct graph candidate: {error}"),
            error.to_string(),
        ));
    }
    if let Err(error) = workspace.mark_phase(RunPhase::Published, None, None) {
        return Err(abort(
            workspace,
            format!("failed to journal completed direct publication: {error}"),
            error.to_string(),
        ));
    }
    Ok(workspace)
}
