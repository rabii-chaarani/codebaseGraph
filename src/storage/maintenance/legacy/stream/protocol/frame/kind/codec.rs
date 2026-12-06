use crate::storage::locks::{FixedControlError, FixedControlProblem};

use crate::storage::maintenance::legacy::stream::protocol::frame::kind::LegacyFrameKind;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::storage::maintenance::legacy::stream) enum AppendRole {
    Staging,
    Cache,
    Checkpoint,
    Cohort,
}

impl LegacyFrameKind {
    pub(in crate::storage::maintenance::legacy::stream) fn byte(self) -> u8 {
        self as u8
    }

    pub(in crate::storage::maintenance::legacy::stream) fn parse(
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
    pub(in crate::storage::maintenance::legacy::stream) fn checkpoint(self) -> bool {
        matches!(
            self,
            Self::AssociationCheckpoint
                | Self::StagingCheckpoint
                | Self::StagingSeal
                | Self::NativeCohort
        )
    }

    pub(in crate::storage::maintenance::legacy::stream) fn append_role(self) -> AppendRole {
        match self {
            Self::CacheCertificate => AppendRole::Cache,
            Self::AssociationCheckpoint => AppendRole::Checkpoint,
            Self::NativeCohort => AppendRole::Cohort,
            Self::StagingRows
            | Self::StagingPayload
            | Self::StagingCheckpoint
            | Self::StagingSeal => AppendRole::Staging,
        }
    }
}
