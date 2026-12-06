use std::io::ErrorKind;

use crate::storage::locks::{FixedControlError, FixedFileStamp, RootedDirectory};

use super::super::super::super::errors::fixed_invalid;
use super::super::digest::file_digest;
use super::Intent;

pub(super) fn observe(
    root: &RootedDirectory,
    intent: &mut Intent,
    index: usize,
    name: &[u8],
) -> Result<Option<FixedFileStamp>, FixedControlError> {
    let file = match root.open_readonly_file(name) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let (digest, stamp) = file_digest(&file)?;
    let spec = &mut intent.spec;
    if intent.terminal.is_some() {
        spec.present |= 1 << index;
        spec.entries[index] = stamp.identity();
        spec.entry_digests[index] = digest;
    } else if spec.present & (1 << index) == 0
        || spec.entries[index] != stamp.identity()
        || spec.entry_digests[index] != digest
    {
        return Err(fixed_invalid());
    }
    Ok(Some(stamp))
}
