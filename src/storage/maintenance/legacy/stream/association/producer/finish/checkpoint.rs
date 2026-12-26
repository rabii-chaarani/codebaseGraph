use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::legacy::association::LegacyAssociationPreparation;
use {
    crate::storage::maintenance::legacy::stream::association::producer::association_error,
    crate::storage::maintenance::legacy::stream::association::state::AssociationTransportState,
};

pub(super) fn acknowledge(
    transport: &mut AssociationTransportState,
    job: Option<&mut MemoryBox<LegacyAssociationPreparation>>,
    ack: [u8; 32],
) -> Result<(), FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let certificate = transport.pending.ok_or_else(invalid)?;
    if certificate.digest().map_err(association_error)? != ack {
        return Err(invalid());
    }
    job.ok_or_else(invalid)?
        .acknowledge_cache(ack)
        .map_err(association_error)?;
    transport.pending = None;
    transport.checkpoint = None;
    Ok(())
}
