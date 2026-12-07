use super::super::origin::{create_workspace_origin, WorkspaceOriginFile};
use super::{WorkspaceOutputBinding, WorkspaceOutputFile};
use crate::error::NativeError;

impl WorkspaceOutputFile {
    pub(crate) fn origin_binding(&self) -> WorkspaceOutputBinding {
        self.binding
    }

    pub(crate) fn create_origin(&self) -> Result<WorkspaceOriginFile<'_>, NativeError> {
        create_workspace_origin(&self.scope, self.binding, true)
    }
}
