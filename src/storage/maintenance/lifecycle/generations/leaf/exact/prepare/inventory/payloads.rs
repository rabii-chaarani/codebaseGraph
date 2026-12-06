use crate::storage::maintenance::lifecycle::generations::inventory::payload_error::PayloadError;
use crate::storage::maintenance::lifecycle::generations::leaf_capture::capture_leaf;
use crate::storage::maintenance::lifecycle::generations::leaf_hash::hash_leaf;
use {
    crate::storage::maintenance::lifecycle::generations::inventory::leaf::GenerationLeaf,
    crate::storage::maintenance::lifecycle::generations::inventory::GenerationInventory,
};

use super::super::site::Site;

pub(super) fn capture(
    site: &Site,
    selected: usize,
    inventory: &mut GenerationInventory,
    cancel: &dyn Fn() -> bool,
) -> Result<(), PayloadError> {
    for (i, entry) in site.closed.origin.leaves.iter().copied().enumerate() {
        if cancel() {
            return Err(PayloadError::Cancelled);
        }
        if let Some(bound) = entry {
            let stamp = capture_leaf(&site.directory, i, bound)?;
            inventory.leaves[i] = Some(GenerationLeaf::from_observation(i, stamp.len(), stamp));
        }
    }
    let bound = site.closed.origin.leaves[selected].ok_or(PayloadError::MissingBinding)?;
    let stamp = hash_leaf(&site.directory, selected, bound)?;
    inventory.leaves[selected] = Some(GenerationLeaf::from_observation(
        selected,
        stamp.len(),
        stamp,
    ));
    Ok(())
}
