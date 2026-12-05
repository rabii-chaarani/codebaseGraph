use crate::storage::locks::{FixedControlError, FixedControlProblem};

use crate::storage::maintenance_legacy_stream::protocol::frame::kind::LegacyFrameKind;

impl LegacyFrameKind {
    pub(in crate::storage::maintenance_legacy_stream) fn byte(self) -> u8 {
        self as u8
    }

    pub(in crate::storage::maintenance_legacy_stream) fn parse(
        value: u8,
    ) -> Result<Self, FixedControlError> {
        let kinds = [
            Self::CacheCertificate,
            Self::AssociationCheckpoint,
            Self::StagingRows,
            Self::StagingPayload,
            Self::StagingCheckpoint,
            Self::StagingSeal,
            Self::NativeCohort,
        ];
        kinds
            .get(usize::from(value.wrapping_sub(1)))
            .copied()
            .ok_or(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ))
    }
    pub(in crate::storage::maintenance_legacy_stream) fn checkpoint(self) -> bool {
        matches!(
            self,
            Self::AssociationCheckpoint
                | Self::StagingCheckpoint
                | Self::StagingSeal
                | Self::NativeCohort
        )
    }
}
