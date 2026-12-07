use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::stream::protocol::header::identity::StreamIdentity;
use {
    crate::storage::maintenance::legacy::staging::StagingAssociation,
    crate::storage::maintenance::legacy::staging::StagingProjectionCheckpoint,
};

pub(super) fn seal(identity: &StreamIdentity, payload: &[u8]) -> Result<(), FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let seal = StagingAssociation::decode(payload.try_into().map_err(|_| invalid())?)
        .map_err(|_| invalid())?;
    check_context(identity, seal.source_context())
}

pub(super) fn checkpoint(
    identity: &StreamIdentity,
    payload: &[u8],
) -> Result<(), FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let checkpoint =
        StagingProjectionCheckpoint::decode(payload.try_into().map_err(|_| invalid())?)
            .map_err(|_| invalid())?;
    check_context(identity, checkpoint.source_context())
}

fn check_context(identity: &StreamIdentity, context: [u8; 32]) -> Result<(), FixedControlError> {
    if context != identity.source.digest() {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    Ok(())
}
