use std::fs::File;

use crate::storage::{
    layout::generation::file_evidence::stamp::stamp,
    locks::{FixedFileStamp, RootedDirectory},
    maintenance::lifecycle::{
        generation_gate::receipts::origin::leaf::BoundLeaf,
        generations::{inventory::payload_error::PayloadError, names::NAMES},
    },
};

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
