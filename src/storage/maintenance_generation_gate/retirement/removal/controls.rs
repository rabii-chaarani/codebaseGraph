use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_generation_gate::receipts::evidence::RemovalEvidence;
use crate::storage::maintenance_generation_gate::scratch::RemovalScratch;

use super::{leaf, names};

pub(super) fn remove(
    root: &RootedDirectory,
    directory: &RootedDirectory,
    evidence: RemovalEvidence<'_>,
    scratch: &mut RemovalScratch,
    grant: &mut MutationGrant,
) -> Result<(), NativeError> {
    let resource = scratch.resource;
    let manifest = scratch.manifest;
    let names = names::controlled(&resource, &manifest, evidence);
    let seen = names::inspect(directory, scratch, &names, grant)?;
    let held = leaf::lock(directory, &names, &seen, grant)?;
    scratch.run(root, scratch.close_end, grant)?;
    leaf::remove(directory, &names, &seen, grant)?;
    // Windows requires descendant handles released before directory removal.
    drop(held);
    Ok(())
}
