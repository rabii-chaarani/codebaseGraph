use super::super::{source, staging, stream, MemoryBox};
use super::retire::LegacyStagingCohortDone;

// These fixed effect descriptors are retained in charged work and consumed without allocation under authority.
#[allow(clippy::large_enum_variant)]
pub(in crate::storage::maintenance::legacy::engine::staging_job) enum StagingAction {
    Recover,
    Enroll(MemoryBox<source::AcceptedLegacyRootCohort>),
    Stream(MemoryBox<stream::PreparedLegacyStreamStep>),
    Retire(staging::StagingAssociation),
    Leaf(MemoryBox<staging::PreparedStagingLeaf>),
    Reopen(LegacyStagingCohortDone),
    Activate,
}
