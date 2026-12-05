use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_staging::{StagingAssociation, StagingProjectionCheckpoint};
use crate::storage::maintenance_legacy_stream::protocol::header::identity::StreamIdentity;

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
