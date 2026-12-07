mod prepare;
mod publish;

use crate::storage::locks;
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::lifecycle::admission::PreparedControlUpdate;

pub(crate) use prepare::prepare_generation_completion;
/// Produced only after the already-prepared completion control was durably
/// published through the actual private-metadata mutation facade. A decoded
/// completion record is deliberately a different, non-authorizing fact.
pub(crate) struct GenerationCohortDone {
    managed: locks::FileIdentity,
    removed: locks::FileIdentity,
    cohort_digest: [u8; 32],
}
impl GenerationCohortDone {
    pub(crate) fn matches(
        &self,
        managed: locks::FileIdentity,
        removed: locks::FileIdentity,
        cohort_digest: [u8; 32],
    ) -> bool {
        self.managed == managed && self.removed == removed && self.cohort_digest == cohort_digest
    }
}
/// Both the control image and cursor are constructed and charged off authority.
/// The root-removal callback may borrow this owner; it never moves or drops it.
pub(crate) struct PreparedGenerationCompletion {
    managed: locks::FileIdentity,
    removed: locks::FileIdentity,
    cohort_digest: [u8; 32],
    update: MemoryBox<PreparedControlUpdate>,
}
