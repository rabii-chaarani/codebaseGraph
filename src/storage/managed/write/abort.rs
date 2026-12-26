use super::ManagedWriteSession;
use crate::error::NativeError;
use crate::storage::run_workspace::RunWorkspace;

impl ManagedWriteSession {
    pub(crate) fn abort(mut self, error: Option<String>) -> Result<(), NativeError> {
        self.finished = true;
        let result = match self.workspace.take() {
            Some(workspace) => workspace.abort(error),
            None => Ok(()),
        };
        drop(self.writer_lease.take());
        result
    }

    pub(super) fn abort_after_error(&mut self, error: NativeError) -> NativeError {
        self.finished = true;
        let error = match self.workspace.take() {
            Some(workspace) => abort_workspace_after_error(workspace, error),
            None => error,
        };
        drop(self.writer_lease.take());
        error
    }
}

pub(super) fn abort_workspace_after_error(
    workspace: RunWorkspace,
    primary: NativeError,
) -> NativeError {
    match workspace.abort(Some(primary.to_string())) {
        Ok(()) => primary,
        Err(cleanup) => NativeError::InvalidInput(format!("{primary}; cleanup failed: {cleanup}")),
    }
}
