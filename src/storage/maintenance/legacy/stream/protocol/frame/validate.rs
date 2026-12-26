mod association;
mod cohort;
mod staging;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::stream::protocol::frame::kind::LegacyFrameKind;

impl LegacyFrameKind {
    pub(in crate::storage::maintenance::legacy::stream) fn validate(
        self,
        bytes: &[u8],
    ) -> Result<(), FixedControlError> {
        match self {
            Self::CacheCertificate => association::cache(bytes),
            Self::AssociationCheckpoint => association::checkpoint(bytes),
            Self::StagingRows => staging::rows(bytes),
            Self::StagingPayload => staging::payload(bytes),
            Self::StagingCheckpoint => staging::checkpoint(bytes),
            Self::StagingSeal => staging::seal(bytes),
            Self::NativeCohort => cohort::validate(bytes),
        }
    }
}

fn fixed<T, E, const N: usize>(
    bytes: &[u8],
    decode: impl FnOnce(&[u8; N]) -> Result<T, E>,
) -> Result<(), FixedControlError> {
    use crate::storage::locks::FixedControlProblem;
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    decode(bytes.try_into().map_err(|_| invalid())?)
        .map(|_| ())
        .map_err(|_| invalid())
}
