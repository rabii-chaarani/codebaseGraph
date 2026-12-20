use super::{invalid_control_io, NativeError, WorkspaceControlPublication, WorkspaceRegistration};
use {
    crate::storage::maintenance::lifecycle::controls::WorkspaceMetadataCreator,
    crate::storage::maintenance::lifecycle::controls::ROOT_METADATA_NAMES,
};

#[derive(Clone, Copy)]
pub(super) struct MetadataRegistration {
    pub(super) index: usize,
    pub(super) creator: WorkspaceMetadataCreator,
}

pub(super) fn for_registration(
    publication: &WorkspaceControlPublication,
    registration: &WorkspaceRegistration,
) -> Result<Option<MetadataRegistration>, NativeError> {
    let binding = publication.binding;
    if binding.scope.root != registration.startup.scope.root
        || binding.parent != registration.startup.scope.root
        || binding.scope.registration != registration.startup.scope_file
        || binding.scope.incarnation != registration.startup.scope.nonce
    {
        return Err(invalid_control_io().into());
    }
    let name = publication.intended_name();
    let Some(index) = ROOT_METADATA_NAMES
        .iter()
        .position(|&expected| expected == name)
    else {
        return Ok(None);
    };
    let creator = WorkspaceMetadataCreator {
        identity: publication.binding.output,
        operation: publication.binding.operation,
        len: publication.len,
        digest: publication.digest,
        receipt: publication.receipt,
    };
    Ok(Some(MetadataRegistration { index, creator }))
}
