use super::{NativeError, RootedDirectory, WorkspaceStartupBinding};
use crate::storage::locks::file_identity;
use crate::storage::maintenance::lifecycle::controls::{
    invalid_control_io, read_exact_image, PublisherBinding, BINDING_NAME,
};
use std::fs::File;

pub(super) struct Verified {
    pub(super) record: PublisherBinding,
    _file: File,
}

pub(super) fn read(
    directory: &RootedDirectory,
    startup: &WorkspaceStartupBinding,
) -> Result<Verified, NativeError> {
    let file = directory.open_readonly_file(BINDING_NAME)?;
    if file_identity(&file)? != startup.scope.publication_binding {
        return Err(invalid_control_io().into());
    }
    let binding = PublisherBinding::decode(&read_exact_image::<512>(&file)?)
        .map_err(|_| invalid_control_io())?;
    if binding.root != startup.scope.root
        || binding.coordination != startup.scope.owner
        || binding.incarnation != startup.scope.nonce
    {
        return Err(invalid_control_io().into());
    }
    Ok(Verified {
        record: binding,
        _file: file,
    })
}
