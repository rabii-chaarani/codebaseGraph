use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_association::LegacyCheckpoint;
use crate::storage::maintenance_legacy_stream::protocol::header::identity::StreamIdentity;

pub(super) fn check(identity: &StreamIdentity, payload: &[u8]) -> Result<(), FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let checkpoint = LegacyCheckpoint::decode(payload.try_into().map_err(|_| invalid())?)
        .map_err(|_| invalid())?;
    if checkpoint.context_digest() != identity.context || !identity.source.matches(&checkpoint) {
        return Err(invalid());
    }
    Ok(())
}
