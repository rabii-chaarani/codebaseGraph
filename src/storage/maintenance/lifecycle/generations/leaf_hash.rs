use crate::storage::layout::generation::file_evidence::recheck::recheck;
use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::leaf::BoundLeaf;
use crate::storage::maintenance::lifecycle::generations::inventory::payload_error::PayloadError;
use crate::storage::maintenance::lifecycle::generations::leaf_source::open;
use crate::storage::maintenance::lifecycle::origin::hash_payload;

pub(in crate::storage::maintenance::lifecycle::generations) fn hash_leaf(
    directory: &RootedDirectory,
    index: usize,

    bound: BoundLeaf,
) -> Result<FixedFileStamp, PayloadError> {
    let (file, before) = open(directory, index, bound)?;
    let (len, hash) = hash_payload(&file)?;
    recheck(before, &file)?;
    if len != bound.len || hash != bound.hash {
        return Err(PayloadError::StampMismatch);
    }
    Ok(before)
}
