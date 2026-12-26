use super::{workspace_fifo_pin_name, WorkspaceCreatedFifo, WorkspaceOutputBinding};
use crate::{
    error::NativeError,
    storage::maintenance::lifecycle::controls::{
        create_workspace_origin, invalid_control_io, WorkspaceOriginFile,
    },
};

impl WorkspaceCreatedFifo {
    pub(crate) fn origin_binding(&self) -> WorkspaceOutputBinding {
        self.binding
    }

    pub(crate) fn create_origin(&self) -> Result<WorkspaceOriginFile<'_>, NativeError> {
        self.scope.revalidate()?;
        let pin = self.pin.as_ref().ok_or_else(invalid_control_io)?;
        if pin.identity()? != self.binding.output {
            return Err(invalid_control_io().into());
        }
        self.parent
            .open_pinned_fifo(b"writers.fifo", self.binding.output, 2)?;
        self.scope.origins.open_pinned_fifo(
            &workspace_fifo_pin_name(&self.binding),
            self.binding.output,
            2,
        )?;
        create_workspace_origin(&self.scope, self.binding, true)
    }
}
