mod publish;
mod transition;

use super::super::{
    source, staging, LegacyClosedVersion, LegacySourceOwner, MemoryBox, MemoryReservation,
    RootedDirectory,
};

pub(in crate::storage::maintenance::legacy::engine) struct StagingJob {
    pub(in crate::storage::maintenance::legacy::engine::staging_job) scope:
        MemoryBox<source::PreparedLegacyStagingScope>,
    pub(in crate::storage::maintenance::legacy::engine::staging_job) owner:
        Option<LegacySourceOwner>,
    pub(in crate::storage::maintenance::legacy::engine::staging_job) root: RootedDirectory,
    pub(in crate::storage::maintenance::legacy::engine::staging_job) original:
        Option<LegacyClosedVersion>,
    pub(in crate::storage::maintenance::legacy::engine::staging_job) projection:
        Option<MemoryBox<staging::StagingProjection>>,
    pub(in crate::storage::maintenance::legacy::engine::staging_job) pending:
        Option<MemoryBox<staging::StagingProjectionBatch>>,
    pub(in crate::storage::maintenance::legacy::engine::staging_job) seal:
        Option<staging::StagingAssociation>,
    pub(in crate::storage::maintenance::legacy::engine::staging_job) _floor: MemoryReservation,
}
