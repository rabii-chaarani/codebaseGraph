use super::{WorkspaceStartupBinding, WorkspaceStartupGuard};
use crate::error::NativeError;
use crate::storage::locks::open_existing_shared_coordination;
use crate::storage::maintenance::lifecycle::controls::invalid_control_io;

impl WorkspaceStartupBinding {
    pub(crate) fn acquire(&self) -> Result<WorkspaceStartupGuard, NativeError> {
        let gate = open_existing_shared_coordination(&self.gate)?;
        if !gate.is_current()? || gate.identity()? != self.scope.startup_gate {
            return Err(invalid_control_io().into());
        }
        self.check_building()?;
        Ok(WorkspaceStartupGuard {
            gate,
            binding: self.clone(),
            _same_thread: std::marker::PhantomData,
        })
    }
}

impl WorkspaceStartupGuard {
    pub(crate) fn recheck_building(&self) -> Result<(), NativeError> {
        if !self.gate.is_current()? {
            return Err(invalid_control_io().into());
        }
        self.binding.check_building()
    }
}
