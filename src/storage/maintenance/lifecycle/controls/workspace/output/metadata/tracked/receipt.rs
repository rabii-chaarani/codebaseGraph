use super::{WorkspaceCreatedControl, WorkspaceOutputBinding};
use crate::error::NativeError;
use crate::storage::locks::{created_file_nonce, file_identity};
use {
    crate::storage::maintenance::lifecycle::controls::create_workspace_origin,
    crate::storage::maintenance::lifecycle::controls::invalid_control_io,
    crate::storage::maintenance::lifecycle::controls::WorkspaceOriginFile,
};

impl WorkspaceCreatedControl {
    pub(crate) fn origin_binding(&self) -> WorkspaceOutputBinding {
        self.binding
    }

    pub(crate) fn intended_name(&self) -> &[u8] {
        self.intended.as_bytes()
    }

    pub(crate) fn create_origin(&self) -> Result<WorkspaceOriginFile<'_>, NativeError> {
        if file_identity(self.fresh.file())? != self.binding.output
            || created_file_nonce(self.fresh.file())? != Some(self.binding.operation)
        {
            return Err(invalid_control_io().into());
        }
        let origin = create_workspace_origin(&self.scope, self.binding, true)?;
        self.receipt.set(Some(origin.identity()));
        Ok(origin)
    }
}
