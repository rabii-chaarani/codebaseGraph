use super::super::{LockMode, LockedFile, ReferenceMutation, WorkspaceRegistration};
use super::{invalid_control_io, NativeError};
use crate::storage::maintenance_controls::WorkspaceDisposition;
use crate::storage::maintenance_controls::WorkspacePhase;

mod seal;

impl WorkspaceRegistration {
    pub(crate) fn terminal(
        &self,
        owner: &LockedFile,
        mutation: &ReferenceMutation<'_>,
        disposition: WorkspaceDisposition,
    ) -> Result<(), NativeError> {
        if disposition == WorkspaceDisposition::None {
            return Err(invalid_control_io().into());
        }
        // Retire before taking the exclusive startup gate. The update checks
        // again under that gate so a newly admitted child defers closure.
        crate::storage::run_workspace::ensure_persisted_cleanup_allowed(&self.startup.root)?;
        crate::storage::containment::ensure_registry_empty(&self.startup.root)
            .map_err(NativeError::InvalidInput)?;
        self.update(owner, mutation, LockMode::Exclusive, &mut |control| {
            seal::apply(self, control, disposition)
        })
    }

    pub(in crate::storage) fn terminal_complete(&self) -> Result<bool, NativeError> {
        let control = self.startup_binding().read_control()?;
        Ok(matches!(
            control.phase,
            WorkspacePhase::Quiescent | WorkspacePhase::Retiring
        ) && control.disposition != WorkspaceDisposition::None
            && control.registered == control.closed
            && control.source_epoch == control.sealed_source)
    }
}
