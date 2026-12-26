use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::association::LegacyCacheCertificate;
use crate::storage::maintenance::legacy::staging::StagingProjectionCheckpoint;

pub(super) fn cache(payload: &[u8]) -> Result<[u8; 32], FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    LegacyCacheCertificate::decode(payload.try_into().map_err(|_| invalid())?)
        .map_err(|_| invalid())?
        .digest()
        .map_err(|_| invalid())
}

pub(super) fn staging(payload: &[u8]) -> Result<[u8; 32], FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    Ok(
        StagingProjectionCheckpoint::decode(payload.try_into().map_err(|_| invalid())?)
            .map_err(|_| invalid())?
            .digest(),
    )
}
