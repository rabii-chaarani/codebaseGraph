use super::super::origin::{create_workspace_origin, WorkspaceOriginFile};
use super::WorkspaceCompletedOutput;
use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::controls::invalid_control_io;

mod proof;

impl WorkspaceCompletedOutput {
    pub(crate) fn create_origin(&self) -> Result<WorkspaceOriginFile<'_>, NativeError> {
        create_workspace_origin(&self.scope, self.binding, true)
    }

    pub(crate) fn open_origin(&self) -> Result<WorkspaceOriginFile<'_>, NativeError> {
        self.scope.revalidate()?;
        if !proof::matches(self)? {
            return Err(invalid_control_io().into());
        }
        create_workspace_origin(&self.scope, self.binding, false)
    }
}
