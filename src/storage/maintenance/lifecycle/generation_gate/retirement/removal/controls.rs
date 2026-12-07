use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::closed::ClosedReceipts;
use crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch;

use super::{leaf, names};

pub(super) fn remove(
    root: &RootedDirectory,
    directory: &RootedDirectory,
    records: &ClosedReceipts,
    scratch: &mut RemovalScratch,
    grant: &mut MutationGrant,
) -> Result<(), NativeError> {
    let resource = scratch.resource;
    let manifest = scratch.manifest;
    let origin = &records.origin;
    let ids = [
        Some(origin.receipt),
        Some(records.final_record.receipt),
        Some(origin.lease),
        Some(origin.family),
        Some(origin.resource),
        Some(origin.manifest_resource),
        origin.native_lock,
    ];
    let controlled = names::controlled(&resource, &manifest, ids);
    let seen = names::inspect(directory, scratch, &controlled, grant)?;
    let held = leaf::lock(directory, &controlled, &seen, grant)?;
    scratch.run(root, scratch.close_end, grant)?;
    leaf::remove(directory, &controlled, &seen, grant)?;
    // Windows requires descendant handles released before directory removal.
    drop(held);
    Ok(())
}
