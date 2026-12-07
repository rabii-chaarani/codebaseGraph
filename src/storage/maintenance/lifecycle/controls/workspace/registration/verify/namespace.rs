use super::{file_identity, NativeError, RootedDirectory};
use {
    crate::storage::maintenance::lifecycle::controls::WorkspaceBinding,
    crate::storage::maintenance::lifecycle::controls::BINDING_NAME,
};

pub(super) fn matches(
    directory: &RootedDirectory,
    scope: &WorkspaceBinding,
) -> Result<bool, NativeError> {
    Ok(
        file_identity(&directory.open_readonly_file(b"lease.lock")?)? == scope.owner
            && file_identity(&directory.open_readonly_file(BINDING_NAME)?)?
                == scope.publication_binding,
    )
}
