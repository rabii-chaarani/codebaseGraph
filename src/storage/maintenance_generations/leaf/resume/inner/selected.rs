use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance_generation_gate::receipts::origin::count::PAYLOADS;
use crate::storage::maintenance_generations::inventory::{
    leaf::GenerationLeaf, payload_error::PayloadError,
};
use crate::storage::maintenance_generations::leaf_control::control_leaf;
use crate::storage::maintenance_generations::leaf_hash::hash_leaf;
use crate::storage::maintenance_generations::proof::BoundProof;

use super::input::Request;

mod detached;

fn observe_stamp(
    root: &RootedDirectory,
    directory: &RootedDirectory,
    request: &Request<'_>,
    proof: &BoundProof<'_>,
) -> Result<(FixedFileStamp, u64), PayloadError> {
    let index = request.selected;
    if let Some(name) = request.detached {
        return detached::verify(root, &name, index, proof);
    }
    if index < PAYLOADS {
        let bound = proof.records.origin.leaves[index].ok_or(PayloadError::MissingBinding)?;
        let stamp = hash_leaf(directory, index, bound)?;
        return Ok((stamp, stamp.len()));
    }
    let (_, bytes) = proof.receipt(index);
    control_leaf(directory, index, bytes)?.ok_or(PayloadError::StampMismatch)
}

pub(super) fn observe(
    root: &RootedDirectory,
    directory: &RootedDirectory,
    request: &Request<'_>,
    proof: &BoundProof<'_>,
) -> Result<GenerationLeaf, PayloadError> {
    let (stamp, length) = observe_stamp(root, directory, request, proof)?;
    Ok(GenerationLeaf::from_observation(
        request.selected,
        length,
        stamp,
    ))
}
