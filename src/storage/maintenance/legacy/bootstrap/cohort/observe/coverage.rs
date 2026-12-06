mod epoch;
mod receipts;

use super::root::ObservedRoot;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::{FixedControlError, FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::bootstrap::legacy_cohort_scope;

pub(super) struct Coverage {
    pub(super) artifact: RootedDirectory,
    pub(super) scope: [u8; 32],
    pub(super) cohort_stamp: FixedFileStamp,
    pub(super) scope_stamp: FixedFileStamp,
}

pub(super) fn observe(
    target: &MaintenanceTarget,
    root: &ObservedRoot,
    memory: &CleanupMemory,
) -> Result<Option<Coverage>, FixedControlError> {
    let artifact = root.root.open_directory_readonly(b"artifacts")?;
    if artifact.identity() != root.control.record.cache {
        return Ok(None);
    }
    let scope = legacy_cohort_scope(target, &root.path, &root.path.join("artifacts"), memory)?;
    if scope != root.control.record.confirmation || !epoch::verified(&root.path)? {
        return Ok(None);
    }
    let (cohort_stamp, scope_stamp) = receipts::capture(&artifact)?;
    Ok(Some(Coverage {
        artifact,
        scope,
        cohort_stamp,
        scope_stamp,
    }))
}
