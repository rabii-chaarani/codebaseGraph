use super::{
    FixedFileStamp, LegacyClosedVersion, LegacyStagingCohortDone, LegacyStagingCohortLeaf,
};

impl LegacyStagingCohortLeaf {
    pub(crate) fn association(
        &self,
    ) -> &crate::storage::maintenance::legacy::staging::StagingAssociation {
        &self.association
    }
    pub(crate) fn certificate(
        &self,
    ) -> &crate::storage::maintenance::legacy::staging::StagingPayloadCertificate {
        &self.certificate
    }
    pub(crate) fn original_source(
        &self,
    ) -> &crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion {
        &self.original_source
    }
}
impl LegacyStagingCohortDone {
    pub(crate) fn original_source(&self) -> &LegacyClosedVersion {
        &self.original
    }
    pub(crate) fn directory_stamp(&self) -> FixedFileStamp {
        self.directory
    }
}
