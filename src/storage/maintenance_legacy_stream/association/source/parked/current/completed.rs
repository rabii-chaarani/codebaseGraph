use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_stream::association::{
    context::AssociationRequest, state::result::AssociationComplete,
};
use crate::storage::maintenance_ownership::expected_reference_current;

pub(in crate::storage::maintenance_legacy_stream::association::source::parked) fn require_complete(
    request: &AssociationRequest<'_>,
    complete: &AssociationComplete,
) -> Result<(), FixedControlError> {
    complete
        .association
        .database_stamp()
        .recheck(&complete.database)?;
    complete
        .association
        .manifest_stamp()
        .recheck(&complete.manifest)?;
    if !expected_reference_current(request.domain, request.expected, request.memory)? {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    Ok(())
}
