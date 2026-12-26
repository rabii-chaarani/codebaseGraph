mod access;

use super::LegacyClosedVersion;
use crate::storage::locks::FixedFileStamp;

pub(crate) struct LegacyStagingCohortLeaf {
    pub(in crate::storage::maintenance::legacy::engine::staging_job::retire) association:
        crate::storage::maintenance::legacy::staging::StagingAssociation,
    pub(in crate::storage::maintenance::legacy::engine::staging_job::retire) certificate:
        crate::storage::maintenance::legacy::staging::StagingPayloadCertificate,
    pub(in crate::storage::maintenance::legacy::engine::staging_job::retire) original_source:
        crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion,
}
/// Minted only after authenticating the completed exact private cohort and
/// observing every recorded payload absent under the unchanged closed source.
pub(crate) struct LegacyStagingCohortDone {
    pub(in crate::storage::maintenance::legacy::engine::staging_job::retire) original:
        LegacyClosedVersion,
    pub(in crate::storage::maintenance::legacy::engine::staging_job::retire) directory:
        FixedFileStamp,
}
