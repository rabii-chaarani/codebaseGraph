use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::stream::association::state::AssociationTransportState;

pub(super) fn cache<T>(
    transport: &AssociationTransportState,
    encode: impl FnOnce(&[u8]) -> Result<T, FixedControlError>,
) -> Result<T, FixedControlError> {
    let mut bytes = [0; 768];
    transport.pending.ok_or_else(invalid)?.encode(&mut bytes);
    encode(&bytes)
}

pub(super) fn checkpoint<T>(
    transport: &AssociationTransportState,
    encode: impl FnOnce(&[u8]) -> Result<T, FixedControlError>,
) -> Result<T, FixedControlError> {
    let mut bytes = [0; 2048];
    transport
        .checkpoint
        .as_ref()
        .ok_or_else(invalid)?
        .encode(&mut bytes);
    encode(&bytes)
}

fn invalid() -> FixedControlError {
    FixedControlError::Invalid(FixedControlProblem::InvalidRecord)
}
