use super::binding::name;
use super::*;
use crate::storage::locks::{file_identity, path_identity, RootedDirectory};
use std::path::Path;
pub(super) fn recheck(
    root: &RootedDirectory,
    parent: &Path,
    db: &Path,
    pin: &File,
) -> Result<(), NativeError> {
    let current = root.open_metadata_file(name(db))?;
    if path_identity(parent)? != root.identity() || file_identity(&current)? != file_identity(pin)?
    {
        return Err(unbound());
    }
    Ok(())
}
