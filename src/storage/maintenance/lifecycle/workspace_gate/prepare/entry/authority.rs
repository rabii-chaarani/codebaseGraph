use std::path::Path;

use crate::storage::locks::{FileIdentity, FixedControlError};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;

use super::super::{authority, budget};

mod intent;

pub(super) struct PreparedAuthority {
    pub(super) budget: budget::Budget,
    pub(super) authority: authority::Authority,
    pub(super) reference: (FileIdentity, FileIdentity, [u8; 32], FileIdentity),
}

pub(super) fn observe(
    root: &Path,
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
) -> Result<PreparedAuthority, FixedControlError> {
    let mut budget = budget::reserve(root, domain, memory)?;
    let reference = budget.epoch.root_facts();
    let authority = authority::observe(domain, reference, &mut budget.scratch, memory)?;

    Ok(PreparedAuthority {
        budget,
        authority,
        reference,
    })
}
