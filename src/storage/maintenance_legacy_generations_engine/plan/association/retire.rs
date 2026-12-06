use super::{FixedControlError, Job, LegacyNativeWork, MemoryBox};
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_generations_engine::{prepare_transition, work, Action};
use crate::storage::maintenance_legacy_guard::LegacyPhase;

pub(super) fn prepare(
    mut job: MemoryBox<Job>,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    prepare_transition(&mut job, LegacyPhase::Retiring, memory)?;
    work(job, Action::Retire, memory)
}
