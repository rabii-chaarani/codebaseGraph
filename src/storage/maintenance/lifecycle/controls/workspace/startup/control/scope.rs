use super::{NativeError, RootedDirectory, WorkspaceStartupBinding};
use crate::storage::locks::file_identity;
use crate::storage::maintenance::lifecycle::controls::{
    invalid_control_io, read_exact_image, WORKSPACE_SCOPE_NAME,
};
use std::fs::File;

pub(super) fn verify(
    directory: &RootedDirectory,
    startup: &WorkspaceStartupBinding,
) -> Result<File, NativeError> {
    let scope = directory.open_readonly_file(WORKSPACE_SCOPE_NAME)?;
    if file_identity(&scope)? != startup.scope_file
        || read_exact_image::<512>(&scope)? != startup.scope.encode()
        || file_identity(&directory.open_readonly_file(b"lease.lock")?)? != startup.scope.owner
    {
        return Err(invalid_control_io().into());
    }
    Ok(scope)
}
