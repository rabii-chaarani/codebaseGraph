use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance_generation_gate::receipts::origin::leaf::BoundLeaf;
use crate::storage::maintenance_generations::inventory::payload_error::PayloadError;
use crate::storage::maintenance_generations::leaf_source::open;

pub(in crate::storage::maintenance_generations) fn capture_leaf(
    directory: &RootedDirectory,
    index: usize,

    bound: BoundLeaf,
) -> Result<FixedFileStamp, PayloadError> {
    let (_file, before) = open(directory, index, bound)?;
    Ok(before)
}
