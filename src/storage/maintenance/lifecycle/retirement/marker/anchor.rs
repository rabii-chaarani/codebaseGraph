use {
    crate::error::NativeError, crate::storage::locks::file_identity,
    crate::storage::locks::path_identity, crate::storage::locks::FileIdentity,
    crate::storage::locks::RootedDirectory,
    crate::storage::maintenance::lifecycle::retirement::invalid,
    crate::storage::maintenance::lifecycle::retirement::DirectLayout,
};

pub(in crate::storage::maintenance::lifecycle::retirement) fn root_anchor(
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
pub(in crate::storage::maintenance::lifecycle::retirement) fn named_writer(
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
