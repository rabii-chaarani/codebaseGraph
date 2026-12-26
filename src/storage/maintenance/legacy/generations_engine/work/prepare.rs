use super::{work, Action, CleanupMemory, FixedControlError, Job, LegacyNativeWork, MemoryBox};
use crate::storage::maintenance::legacy::stream::step::PreparedLegacyStreamStep;

impl LegacyNativeWork {
    pub(crate) fn requires_legacy_confirmation(&self) -> bool {
        false
    }

    pub(in crate::storage::maintenance::legacy::generations_engine) fn prepare_completion(
        job: MemoryBox<Job>,
        memory: &CleanupMemory,
    ) -> Result<Option<MemoryBox<Self>>, FixedControlError> {
        work(job, Action::Complete, memory)
    }

    pub(in crate::storage::maintenance::legacy::generations_engine) fn prepare_custody(
        job: MemoryBox<Job>,
        step: MemoryBox<PreparedLegacyStreamStep>,
        memory: &CleanupMemory,
    ) -> Result<Option<MemoryBox<Self>>, FixedControlError> {
        work(job, Action::Custody(step), memory)
    }
}
