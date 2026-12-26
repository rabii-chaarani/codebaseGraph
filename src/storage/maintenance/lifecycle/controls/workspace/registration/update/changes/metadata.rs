use super::super::{LockMode, LockedFile, ReferenceMutation, WorkspaceRegistration};
use super::{advance_epochs, invalid_control_io, NativeError, WorkspaceControl};
use crate::storage::maintenance::lifecycle::controls::WorkspaceControlPublication;

mod proof;

impl WorkspaceRegistration {
    pub(crate) fn record_metadata(
        &self,
        owner: &LockedFile,
        mutation: &ReferenceMutation<'_>,
        publication: &WorkspaceControlPublication,
    ) -> Result<(), NativeError> {
        let Some(metadata) = proof::for_registration(publication, self)? else {
            return Ok(());
        };
        self.update(owner, mutation, LockMode::Shared, &mut |control| {
            apply(control, metadata)
        })
    }
}

fn apply(
    control: &mut WorkspaceControl,
    metadata: proof::MetadataRegistration,
) -> Result<(), NativeError> {
    if !control.phase.is_active() {
        return Err(invalid_control_io().into());
    }
    control.metadata_creators[metadata.index] = Some(metadata.creator);
    advance_epochs(control)
}
