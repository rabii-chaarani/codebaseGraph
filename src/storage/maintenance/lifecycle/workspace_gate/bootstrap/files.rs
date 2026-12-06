use std::io::Write;

use crate::error::NativeError;
use crate::storage::locks::{file_identity, read_fixed_range, FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::controls::SELECTOR_BYTES;

use super::super::errors::invalid;

pub(super) fn create_image(
    root: &RootedDirectory,
    name: &[u8],
    bytes: &[u8],
) -> Result<FileIdentity, NativeError> {
    let mut file = root.create_new(name)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    let id = file_identity(&file)?;
    if file.metadata()?.len() != bytes.len() as u64 {
        return Err(invalid());
    }
    let mut read = [0u8; SELECTOR_BYTES];
    read_fixed_range(&file, 0, &mut read[..bytes.len()])?;
    if read[..bytes.len()] != *bytes {
        return Err(invalid());
    }
    Ok(id)
}
