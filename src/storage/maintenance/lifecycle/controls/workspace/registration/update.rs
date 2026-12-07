use super::authority::WorkspaceOwnerCapability;
use super::WorkspaceRegistration;
use crate::error::NativeError;
use crate::storage::locks::{LockMode, LockedFile};
use crate::storage::maintenance::lifecycle::controls::WorkspaceControl;
use crate::storage::maintenance::lifecycle::ownership::ReferenceMutation;

mod changes;
mod lock;
mod publish;

impl WorkspaceRegistration {
    pub(super) fn update(
        &self,
        owner: &LockedFile,
        mutation: &ReferenceMutation<'_>,
        mode: LockMode,
        change: &mut impl FnMut(&mut WorkspaceControl) -> Result<(), NativeError>,
    ) -> Result<(), NativeError> {
        let gate = lock::gate(self, mode)?;
        let _writers = lock::writers(self, mode)?;
        let mut capability = WorkspaceOwnerCapability {
            registration: self,
            owner,
            mutation,
            gate: &gate,
        };
        publish::control(&mut capability, change)
    }
}
