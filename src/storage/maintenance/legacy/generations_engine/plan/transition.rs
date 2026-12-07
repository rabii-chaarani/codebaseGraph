use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::generations_engine::{invalid, Job};
use crate::storage::maintenance::legacy::guard::LegacyPhase;
pub(in crate::storage::maintenance::legacy::generations_engine) fn prepare_transition(
    job: &mut Job,
    next: LegacyPhase,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    job.scope
        .prepare_transition(job.owner.as_ref().ok_or_else(invalid)?, next, memory)
}
