use crate::storage::{
    locks::{FixedFileStamp, RootedDirectory},
    maintenance::lifecycle::{
        generation_gate::receipts::origin::leaf::BoundLeaf,
        generations::{inventory::payload_error::PayloadError, leaf_source::open},
    },
};

pub(in crate::storage::maintenance::lifecycle::generations) fn capture_leaf(
    directory: &RootedDirectory,
    index: usize,

    bound: BoundLeaf,
) -> Result<FixedFileStamp, PayloadError> {
    let (_file, before) = open(directory, index, bound)?;
    Ok(before)
}
