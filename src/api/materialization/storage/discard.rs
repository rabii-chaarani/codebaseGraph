use super::*;
impl StorageExecution {
    pub(in crate::api::materialization) fn finish_without_publish(self) -> Result<(), String> {
        match self {
            Self::Direct {
                session, workspace, ..
            } => {
                let cleanup_error = cleanup_direct_candidate(&session).err();
                let workspace_error = workspace.finish().err().map(|error| error.to_string());
                session.finish();
                match (cleanup_error, workspace_error) {
                    (None, None) => Ok(()),
                    (Some(primary), secondary) => Err(append_cleanup_error(primary, secondary)),
                    (None, Some(error)) => Err(error),
                }
            }
            Self::Managed { session, .. } => session
                .abort(None)
                .map_err(|error| format!("failed to discard no-op materialization: {error}")),
        }
    }
}
