use super::{FixedFileStamp, ReferenceEpochRecord};
use {
    crate::storage::maintenance::lifecycle::ownership::ArtifactCohortRecord,
    crate::storage::maintenance::lifecycle::ownership::CohortOrigin,
};

pub(super) fn matches_epoch(
    cohort: &ArtifactCohortRecord,
    stamp: &FixedFileStamp,
    epoch: &ReferenceEpochRecord,
) -> bool {
    cohort.origin == CohortOrigin::GuardedCreation
        && stamp.identity() == epoch.cohort
        && cohort.root == epoch.root
        && cohort.coordination == epoch.use_lock
        && cohort.coordination_incarnation == epoch.use_incarnation
}
