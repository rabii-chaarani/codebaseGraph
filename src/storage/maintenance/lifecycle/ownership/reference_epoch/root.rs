use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::LockedFile;

use super::super::ReferenceEpochRecord;

mod cohort;
mod controls;

pub(in crate::storage::maintenance::lifecycle::ownership) fn epoch_root_matches(
    root: &Path,
    record: &ReferenceEpochRecord,
    held_root_use: Option<&LockedFile>,
) -> Result<bool, NativeError> {
    controls::reject_aliases(root)?;
    let Some(cohort) = cohort::open(root, record.cohort)? else {
        return Ok(false);
    };
    let Some(incarnation) = controls::use_incarnation(root, record, held_root_use)? else {
        return Ok(false);
    };
    Ok(cohort.matches(record, incarnation)? && controls::matches(root, record)?)
}
