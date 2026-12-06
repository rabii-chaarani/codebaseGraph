mod controls;
mod entries;
mod tokens;

use super::super::Entry;
use super::plan::Plan;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::{FixedControlError, FixedControlScratch};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use std::path::PathBuf;

pub(in crate::storage::maintenance::legacy::bootstrap) struct Captured {
    pub(in crate::storage::maintenance::legacy::bootstrap) entries: [Entry; 10],
    pub(in crate::storage::maintenance::legacy::bootstrap) nonce: [u8; 32],
    pub(in crate::storage::maintenance::legacy::bootstrap) owner_nonce: [u8; 32],
    pub(in crate::storage::maintenance::legacy::bootstrap) job: [u8; 32],
    pub(in crate::storage::maintenance::legacy::bootstrap) controls: controls::Controls,
    pub(in crate::storage::maintenance::legacy::bootstrap) repository: PathBuf,
    pub(in crate::storage::maintenance::legacy::bootstrap) scratch: FixedControlScratch,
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
