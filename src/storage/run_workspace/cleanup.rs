mod close;
mod directory;
mod pending;

#[cfg(test)]
pub(in crate::storage) use self::directory::remove_run_root_confined;
#[cfg(test)]
pub(super) use self::directory::remove_run_tree;

use crate::error::NativeError;
use crate::storage::run_workspace::{RunPhase, RunWorkspace};

impl RunWorkspace {
    #[cfg(test)]
    pub(crate) fn finish(mut self) -> Result<(), NativeError> {
        self.finish_inner(None)
    }

    #[cfg(test)]
    pub(crate) fn abort(mut self, error: Option<String>) -> Result<(), NativeError> {
        self.finish_inner(error)
    }

    pub(super) fn finish_inner(
        &mut self,
        primary_error: Option<String>,
    ) -> Result<(), NativeError> {
        self.require_unshared_owner()?;
        if let Err(error) = self.ensure_cleanup_allowed() {
            return Err(self.retain_after_cleanup_error(primary_error, error));
        }
        if let Some(error) = primary_error.clone() {
            self.mark_phase(RunPhase::Failed, None, Some(error))?;
        }
        self.close_workspace_registration(primary_error.as_deref())?;
        self.release_owner();
        self.remove_after_close(primary_error)
    }
}
