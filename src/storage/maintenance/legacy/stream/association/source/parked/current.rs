mod completed;

pub(super) use completed::require_complete;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use {
    crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion,
    crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner,
};

pub(super) fn require_owner(
    owner: Option<&LegacySourceOwner>,
    closed_source: Option<LegacyClosedVersion>,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    match (closed_source, owner) {
        (Some(original), Some(owner)) => {
            if !owner.is_current(memory)? || !owner.closed_version().same_job_source(&original) {
                return Err(invalid());
            }
        }
        (None, None) => {}
        _ => return Err(invalid()),
    }
    Ok(())
}
