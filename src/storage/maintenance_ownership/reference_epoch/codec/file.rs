use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::{file_identity, path_identity, FileIdentity};

use super::super::super::{invalid, reject_file_alias, REFERENCE_EPOCH_SIZE};

pub(super) fn open(path: &Path) -> Result<(File, FileIdentity), NativeError> {
    reject_file_alias(path)?;
    let identity = path_identity(path)?;
    let file = File::open(path)?;
    if file.metadata()?.len() != REFERENCE_EPOCH_SIZE as u64 || file_identity(&file)? != identity {
        return Err(invalid("reference_epoch_record_invalid"));
    }
    Ok((file, identity))
}

pub(super) fn read(mut file: &File) -> Result<[u8; REFERENCE_EPOCH_SIZE], NativeError> {
    let mut bytes = [0; REFERENCE_EPOCH_SIZE];
    file.read_exact(&mut bytes)?;
    Ok(bytes)
}
