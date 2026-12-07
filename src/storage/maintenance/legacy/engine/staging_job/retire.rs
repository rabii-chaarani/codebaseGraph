mod contents;
mod membership;
mod prepare;
mod types;

pub(super) use prepare::prepare_sealed_staging_work;
pub(crate) use types::{LegacyStagingCohortDone, LegacyStagingCohortLeaf};

use super::super::{staging::StagingAssociation, LegacyClosedVersion};
use super::metadata::slot::ActiveSlot;

pub(in crate::storage::maintenance::legacy::engine::staging_job) struct SealedSlot {
    pub(in crate::storage::maintenance::legacy::engine::staging_job) slot: ActiveSlot,
    pub(in crate::storage::maintenance::legacy::engine::staging_job) original: LegacyClosedVersion,
    pub(in crate::storage::maintenance::legacy::engine::staging_job) seal: StagingAssociation,
}
