mod controls;
mod entries;
mod tokens;

use super::super::Entry;
use super::plan::Plan;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::{FixedControlError, FixedControlScratch};
use crate::storage::maintenance_budget::CleanupMemory;
use std::path::PathBuf;

pub(in crate::storage::maintenance_legacy_bootstrap) struct Captured {
    pub(in crate::storage::maintenance_legacy_bootstrap) entries: [Entry; 10],
    pub(in crate::storage::maintenance_legacy_bootstrap) nonce: [u8; 32],
    pub(in crate::storage::maintenance_legacy_bootstrap) owner_nonce: [u8; 32],
    pub(in crate::storage::maintenance_legacy_bootstrap) job: [u8; 32],
    pub(in crate::storage::maintenance_legacy_bootstrap) controls: controls::Controls,
    pub(in crate::storage::maintenance_legacy_bootstrap) repository: PathBuf,
    pub(in crate::storage::maintenance_legacy_bootstrap) scratch: FixedControlScratch,
}

pub(super) fn read(
    target: &MaintenanceTarget,
    plan: &Plan,
    memory: &CleanupMemory,
) -> Result<Captured, FixedControlError> {
    let (entries, mut scratch) = entries::read(target, plan, memory)?;
    let [nonce, owner_nonce, job] = tokens::generate()?;
    let controls = controls::inspect::read(target, &plan.location, &mut scratch, memory)?;
    Ok(Captured {
        entries,
        nonce,
        owner_nonce,
        job,
        controls,
        repository: target.repository_root.clone(),
        scratch,
    })
}
