use std::fs::File;
use std::path::Path;

use crate::error::NativeError;
use crate::storage::inventory::real_path;
use crate::storage::locks::{file_identity, path_identity, FileIdentity};

use super::super::super::super::super::reject_file_alias;

pub(super) fn identified(path: &Path, identity: FileIdentity) -> Result<Option<File>, NativeError> {
    if !real_path(path) {
        return Ok(None);
    }
    reject_file_alias(path)?;
    let file = File::open(path)?;
    if file_identity(&file)? != identity || path_identity(path)? != identity {
        return Ok(None);
    }
    Ok(Some(file))
}
