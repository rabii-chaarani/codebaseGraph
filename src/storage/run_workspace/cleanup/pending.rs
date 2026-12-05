use super::directory::remove_run_tree;
use crate::error::NativeError;
use crate::storage::run_workspace::{RunPhase, RunWorkspace};

impl RunWorkspace {
    pub(super) fn retain_after_cleanup_error(
        &mut self,
        primary_error: Option<String>,
        error: NativeError,
    ) -> NativeError {
        self.finished = true;
        let _ = self.mark_cleanup_pending(primary_error, &error);
        self.release_owner();
        error
    }

    pub(super) fn remove_after_close(
        &self,
        primary_error: Option<String>,
    ) -> Result<(), NativeError> {
        // Registered roots are subject to the bounded terminal-workspace lane.
        if self.workspace_registration.is_some() {
            return Ok(());
        }
        if let Err(error) = remove_run_tree(&self.root) {
            self.mark_cleanup_pending(primary_error, &error)?;
            return Err(error);
        }
        Ok(())
    }

    fn mark_cleanup_pending(
        &self,
        primary_error: Option<String>,
        cleanup_error: &NativeError,
    ) -> Result<(), NativeError> {
        let message = match primary_error {
            Some(primary) => format!("{primary}; cleanup pending: {cleanup_error}"),
            None => format!("cleanup pending: {cleanup_error}"),
        };
        self.mark_phase(RunPhase::CleanupPending, None, Some(message))
    }
}
