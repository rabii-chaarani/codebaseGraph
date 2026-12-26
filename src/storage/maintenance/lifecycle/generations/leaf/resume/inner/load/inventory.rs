use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::archive::GenerationReceiptRefs;
use crate::storage::maintenance::lifecycle::generations::inventory::allocate::allocate_inventory;
use crate::storage::maintenance::lifecycle::generations::leaf::failure::SelectionError;
use crate::storage::maintenance::lifecycle::generations::leaf::selection::Selection;

use super::super::input::Request;
use super::site::Observation;

pub(super) fn prepare(
    observed: &Observation<'_>,
    request: &Request<'_>,
    memory: &CleanupMemory,
    binding: &mut PreparedTargetBinding,
) -> Result<Selection, SelectionError> {
    let proof = &observed.proof;
    let images = GenerationReceiptRefs {
        origin: &proof.records.origin,
        images: proof.images,
    };
    let mut inventory = allocate_inventory(proof.source_epoch, images, memory)?;
    inventory.leaves[request.selected] = Some(observed.leaf);
    if (request.cancel)() {
        return Err(SelectionError::Cancelled);
    }
    if !binding.is_current().map_err(SelectionError::Admission)? {
        return Err(SelectionError::Changed);
    }
    Ok(Selection {
        inventory,
        selected: request.selected,
        detached: request.detached,
        current: observed.current,
        receipts: observed.receipts,
    })
}
