use super::*;
use crate::storage::{locks, maintenance::lifecycle::controls::WorkspaceControlFile};
pub(super) fn bind(
    output: &WorkspaceControlFile,
    operation: [u8; 32],
) -> Result<Option<[u8; 32]>, NativeError> {
    Ok(match output {
        WorkspaceControlFile::Tracked(tracked) => {
            let _ =
                crate::storage::maintenance::lifecycle::origin::record_created_workspace_control(
                    tracked,
                );
            Some(tracked.origin_binding().operation)
        }
        WorkspaceControlFile::Plain(fresh) => {
            match locks::set_created_file_nonce(fresh.file(), &operation) {
                Ok(()) => {
                    if locks::created_file_nonce(fresh.file())? != Some(operation) {
                        return Err(NativeError::InvalidInput(
                            "transient_artifact_creator_changed".into(),
                        ));
                    }
                    Some(operation)
                }
                Err(error) if error.kind() == std::io::ErrorKind::Unsupported => None,
                Err(error) => return Err(error.into()),
            }
        }
    })
}
