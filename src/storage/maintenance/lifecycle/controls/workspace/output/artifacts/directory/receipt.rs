use super::{WorkspaceCreatedDirectory, WorkspaceOutputBinding};
use crate::error::NativeError;
use crate::storage::locks::created_file_nonce;
use {
    crate::storage::maintenance::lifecycle::controls::create_workspace_origin,
    crate::storage::maintenance::lifecycle::controls::invalid_control_io,
    crate::storage::maintenance::lifecycle::controls::WorkspaceOriginFile,
};

impl WorkspaceCreatedDirectory {
    pub(crate) fn origin_binding(&self) -> WorkspaceOutputBinding {
        self.binding
    }

    pub(crate) fn create_origin(&self) -> Result<WorkspaceOriginFile<'_>, NativeError> {
        self.scope.revalidate()?;
        if self.directory.identity() != self.binding.output
            || self
                .parent
                .open_directory_readonly(&self.binding.name[..usize::from(self.binding.name_len)])?
                .identity()
                != self.binding.output
            || created_file_nonce(&self.directory.pin_handle()?)? != Some(self.binding.operation)
        {
            return Err(invalid_control_io().into());
        }
        create_workspace_origin(&self.scope, self.binding, true)
    }
}
