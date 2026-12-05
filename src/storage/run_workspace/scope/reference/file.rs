mod metadata;

use crate::error::NativeError;
use crate::storage::locks::{file_identity, file_link_count, path_identity, FileIdentity};
use std::{fs::File, path::Path};

pub(super) fn open_scope(path: &Path) -> Result<Option<(File, FileIdentity)>, NativeError> {
    if !metadata::valid_scope_entry(path)? {
        return Ok(None);
    }
    let file = File::open(path)?;
    if file_link_count(&file)? != 1 {
        return Ok(None);
    }
    let observed = path_identity(path)?;
    Ok((observed == file_identity(&file)?).then_some((file, observed)))
}
