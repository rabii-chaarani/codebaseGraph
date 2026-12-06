use std::fs::File;
use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::path_identity;

use super::invalid;

pub(super) fn check(path: &Path) -> Result<(), NativeError> {
    let file = File::open(path)?;
    if crate::storage::locks::file_link_count(&file)? != 1
        || crate::storage::locks::file_identity(&file)? != path_identity(path)?
    {
        return Err(invalid("resource_hardlink_or_identity_ambiguous"));
    }
    Ok(())
}
