mod nonces;
mod paths;

use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::{FixedControlError, COORDINATION_HEADER_BYTES};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use std::path::PathBuf;
use {
    crate::storage::maintenance::legacy::bootstrap::cohort_scope::configured,
    crate::storage::maintenance::legacy::bootstrap::legacy_cohort_scope,
};

pub(super) struct Controls {
    pub(super) paths: [PathBuf; 3],
    pub(super) nonce: [u8; 32],
    pub(super) owner_nonce: [u8; 32],
    pub(super) job: [u8; 32],
    pub(super) headers: [[u8; COORDINATION_HEADER_BYTES]; 3],
    pub(super) cohort_scope: [u8; 32],
}

pub(super) fn prepare(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<Controls, FixedControlError> {
    let mut nonces = nonces::fresh()?;
    let config = configured::read(target, memory)?;
    let cohort_scope = legacy_cohort_scope(
        target,
        &config.storage,
        &config.storage.join("artifacts"),
        memory,
    )?;
    let paths = paths::for_root(&target.state_root);
    nonces::refresh(&mut nonces, &paths)?;
    Ok(Controls {
        paths,
        nonce: nonces.gate,
        owner_nonce: nonces.owner,
        job: nonces.job,
        headers: nonces::headers(&nonces),
        cohort_scope,
    })
}
