use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance::lifecycle::generations::inventory::payload_error::PayloadError;
use crate::storage::maintenance::lifecycle::generations::leaf_control::control_leaf;
use {
    crate::storage::maintenance::lifecycle::generations::inventory::leaf::GenerationLeaf,
    crate::storage::maintenance::lifecycle::generations::inventory::GenerationInventory,
};

use super::super::site::Site;

pub(super) fn capture(
    site: &Site,
    inventory: &mut GenerationInventory,
) -> Result<[Option<FixedFileStamp>; 2], PayloadError> {
    let (origin, origin_len) = control_leaf(&site.directory, 12, &site.closed.images.origin)?
        .ok_or(PayloadError::StampMismatch)?;
    inventory.leaves[12] = Some(GenerationLeaf::from_observation(12, origin_len, origin));
    let (final_record, final_len) =
        control_leaf(&site.directory, 13, &site.closed.images.final_record)?
            .ok_or(PayloadError::StampMismatch)?;
    inventory.leaves[13] = Some(GenerationLeaf::from_observation(
        13,
        final_len,
        final_record,
    ));
    Ok([Some(origin), Some(final_record)])
}
