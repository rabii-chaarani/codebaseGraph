use std::fs::File;

use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance_generation_gate::files::stamp::stamp;
use crate::storage::maintenance_generation_gate::receipts::origin::leaf::BoundLeaf;
use crate::storage::maintenance_generations::inventory::payload_error::PayloadError;
use crate::storage::maintenance_generations::names::NAMES;

pub(super) fn open(
    directory: &RootedDirectory,
    index: usize,
    bound: BoundLeaf,
) -> Result<(File, FixedFileStamp), PayloadError> {
    let file = directory
        .open_readonly_file(NAMES[index])
        .map_err(|e| PayloadError::Open(e.kind()))?;
    let before = stamp(&file)?;
    if before.identity() != bound.id
        || before.len() != bound.len
        || before.binding_digest() != bound.stamp_digest
    {
        return Err(PayloadError::StampMismatch);
    }
    Ok((file, before))
}
