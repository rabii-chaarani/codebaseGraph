use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_stream::association::state::result::AssociationComplete;
use crate::storage::maintenance_ownership::{
    expected_reference_current, ReferenceDomain, ReferenceEpoch,
};

pub(in crate::storage::maintenance_legacy_stream::association::source::parked) fn require_complete(
    domain: &ReferenceDomain,
    epoch: &ReferenceEpoch,
    complete: &AssociationComplete,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    complete
        .association
        .database_stamp()
        .recheck(&complete.database)?;
    complete
        .association
        .manifest_stamp()
        .recheck(&complete.manifest)?;
    if !expected_reference_current(domain, epoch, memory)? {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    Ok(())
}
