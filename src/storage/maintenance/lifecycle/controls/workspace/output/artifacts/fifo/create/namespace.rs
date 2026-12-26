use super::{invalid_control_io, NativeError, Path};
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::lifecycle::controls::WorkspaceStartupBinding;
use std::path::Component;

pub(super) fn resolve(
    path: &Path,
    scope: &WorkspaceStartupBinding,
) -> Result<RootedDirectory, NativeError> {
    let relative = path
        .parent()
        .ok_or_else(invalid_control_io)?
        .strip_prefix(&scope.root)
        .map_err(|_| invalid_control_io())?;
    let mut parent = RootedDirectory::open(&scope.root, scope.scope.root)?;
    for part in relative.components() {
        let Component::Normal(name) = part else {
            return Err(invalid_control_io().into());
        };
        parent = parent.open_directory(name.as_encoded_bytes())?;
    }
    Ok(parent)
}
