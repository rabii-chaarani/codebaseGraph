use super::{NativeError, Path};
use crate::storage::locks::{path_identity, RootedDirectory};
use std::fs::File;
use {
    crate::storage::maintenance::lifecycle::controls::invalid_control_io,
    crate::storage::maintenance::lifecycle::controls::read_exact_image,
    crate::storage::maintenance::lifecycle::controls::WorkspaceBinding,
    crate::storage::maintenance::lifecycle::controls::WORKSPACE_SCOPE_NAME,
};

pub(super) struct Observed {
    pub(super) file: File,
    pub(super) scope: WorkspaceBinding,
    _directory: RootedDirectory,
}

pub(super) fn read(root: &Path) -> Result<Option<Observed>, NativeError> {
    let directory = RootedDirectory::open_readonly_root(root, path_identity(root)?)?;
    let Some(file) = crate::storage::maintenance::missing_as_none(
        directory.open_readonly_file(WORKSPACE_SCOPE_NAME),
    )?
    else {
        return Ok(None);
    };
    let scope = WorkspaceBinding::decode(&read_exact_image::<512>(&file)?)
        .map_err(|_| invalid_control_io())?;
    Ok(Some(Observed {
        file,
        scope,
        _directory: directory,
    }))
}
