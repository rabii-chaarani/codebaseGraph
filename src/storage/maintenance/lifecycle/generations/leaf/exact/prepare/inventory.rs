use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::generations::inventory::allocate::allocate_inventory;
use crate::storage::maintenance::lifecycle::generations::inventory::payload_error::PayloadError;
use crate::storage::maintenance::lifecycle::generations::leaf::selection::Selection;

use super::site::Site;

mod payloads;
mod receipts;

pub(super) fn capture(
    site: &Site,
    selected: usize,
    epoch: u64,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Selection, PayloadError> {
    let mut inventory =
        allocate_inventory(epoch, site.closed.as_refs(), memory).map_err(PayloadError::Resource)?;
    payloads::capture(site, selected, &mut inventory, cancel)?;
    let stamps = receipts::capture(site, &mut inventory)?;
    if cancel() {
        return Err(PayloadError::Cancelled);
    }
    Ok(Selection {
        inventory,
        selected,
        detached: None,
        current: site.current,
        receipts: stamps,
    })
}
