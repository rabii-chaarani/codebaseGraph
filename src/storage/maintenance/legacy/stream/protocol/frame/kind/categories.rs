use super::LegacyFrameKind;

impl LegacyFrameKind {
    pub(in crate::storage::maintenance::legacy::stream) fn is_cache_certificate(self) -> bool {
        self == Self::CacheCertificate
    }
    pub(in crate::storage::maintenance::legacy::stream) fn is_association_checkpoint(self) -> bool {
        self == Self::AssociationCheckpoint
    }
    pub(in crate::storage::maintenance::legacy::stream) fn is_native_cohort(self) -> bool {
        self == Self::NativeCohort
    }
    pub(in crate::storage::maintenance::legacy::stream) fn is_seal(self) -> bool {
        self == Self::StagingSeal
    }
    pub(in crate::storage::maintenance::legacy::stream) fn is_staging_checkpoint(self) -> bool {
        self == Self::StagingCheckpoint
    }
    pub(in crate::storage::maintenance::legacy::stream) fn is_staging_payload(self) -> bool {
        self == Self::StagingPayload
    }
    pub(in crate::storage::maintenance::legacy::stream) fn is_staging_rows(self) -> bool {
        self == Self::StagingRows
    }
    pub(in crate::storage::maintenance::legacy::stream) fn is_association_marker(self) -> bool {
        matches!(self, Self::AssociationCheckpoint | Self::NativeCohort)
    }
    pub(in crate::storage::maintenance::legacy::stream) fn is_staging_marker(self) -> bool {
        matches!(
            self,
            Self::StagingRows | Self::StagingCheckpoint | Self::StagingSeal
        )
    }
}
