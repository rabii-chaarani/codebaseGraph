use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::leaf::BoundLeaf;
use crate::storage::maintenance::lifecycle::generations::inventory::payload_error::PayloadError;
use crate::storage::maintenance::lifecycle::generations::leaf_source::open;

pub(in crate::storage::maintenance::lifecycle::generations) fn capture_leaf(
    directory: &RootedDirectory,
    index: usize,

    bound: BoundLeaf,
) -> Result<FixedFileStamp, PayloadError> {
    let (_file, before) = open(directory, index, bound)?;
    Ok(before)
}
