use super::WorkspaceStartupBinding;
use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance_controls::{WorkspaceControl, WorkspacePhase};

mod binding;
mod frames;
mod scope;

impl WorkspaceStartupBinding {
    pub(in crate::storage::maintenance_controls) fn read_control(
        &self,
    ) -> Result<WorkspaceControl, NativeError> {
        let directory = RootedDirectory::open_readonly_root(&self.root, self.scope.root)?;
        let _scope_file = scope::verify(&directory, self)?;
        let binding = binding::read(&directory, self)?;
        frames::read(&directory, &binding.record, &self.scope.nonce)
    }

    pub(in crate::storage::maintenance_controls) fn check_building(
        &self,
    ) -> Result<(), NativeError> {
        if self.read_control()?.phase != WorkspacePhase::Building {
            return Err(NativeError::InvalidInput(
                "workspace startup is closed".into(),
            ));
        }
        Ok(())
    }
}
