use std::fs::{File, OpenOptions};
use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::{file_identity, FileIdentity};

use super::super::invalid;

pub(super) fn open(path: &Path, identity: FileIdentity) -> Result<File, NativeError> {
    let file = OpenOptions::new().read(true).write(true).open(path)?;
    if file_identity(&file)? != identity {
        return Err(invalid("reference_epoch_identity_changed"));
    }
    Ok(file)
}
