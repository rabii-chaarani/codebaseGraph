use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::controls::WorkspaceDisposition;
use crate::storage::run_workspace::{RunPhase, RunWorkspace};
use std::sync::Arc;

impl RunWorkspace {
    pub(super) fn require_unshared_owner(&mut self) -> Result<(), NativeError> {
        if self
            .lease
            .as_ref()
            .is_some_and(|lease| Arc::strong_count(lease) != 1)
        {
            self.release_owner();
            return Err(NativeError::InvalidInput(
                "workspace still has live phase ownership".into(),
            ));
        }
        Ok(())
    }

    pub(super) fn close_workspace_registration(
        &mut self,
        primary_error: Option<&str>,
    ) -> Result<(), NativeError> {
        let (Some(registration), Some(owner), Some(mutation)) = (
            &self.workspace_registration,
            self.lease.as_deref(),
            self._reference_mutation.as_ref(),
        ) else {
            return Ok(());
        };
        let phase = self.journal()?.phase;
        if phase == RunPhase::Publishing {
            self.release_owner();
            return Err(NativeError::InvalidInput(
                "workspace publication requires recovery".into(),
            ));
        }
        let disposition = if phase == RunPhase::Published {
            WorkspaceDisposition::PublishedConsumed
        } else {
            WorkspaceDisposition::AbortedNotPublished
        };
        registration
            .terminal(owner, mutation, disposition)
            .map_err(|error| {
                self.retain_after_cleanup_error(primary_error.map(str::to_owned), error)
            })
    }
}
