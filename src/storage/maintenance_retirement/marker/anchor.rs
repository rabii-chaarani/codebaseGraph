use crate::{
    error::NativeError,
    storage::{
        locks::{file_identity, path_identity, FileIdentity, RootedDirectory},
        maintenance_retirement::{invalid, DirectLayout},
    },
};

pub(in crate::storage::maintenance_retirement) fn root_anchor(
    layout: &DirectLayout,
    write: bool,
) -> Result<RootedDirectory, NativeError> {
    let root = layout
        .db_path()
        .parent()
        .ok_or_else(|| invalid("direct_marker_missing_parent"))?;
    let id = path_identity(root)?;
    Ok(if write {
        RootedDirectory::open(root, id)?
    } else {
        RootedDirectory::open_readonly_root(root, id)?
    })
}
pub(in crate::storage::maintenance_retirement) fn named_writer(
    anchor: &RootedDirectory,
    layout: &DirectLayout,
) -> Result<FileIdentity, NativeError> {
    let path = layout.writer_lock_path();
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| invalid("direct_marker_writer_name"))?;
    file_identity(&anchor.open_readonly_file(name.as_bytes())?)
}
