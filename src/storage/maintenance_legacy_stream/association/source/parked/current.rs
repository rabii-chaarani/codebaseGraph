mod completed;

pub(super) use completed::require_complete;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_stream::association::context::AssociationRequest;
use crate::storage::maintenance_legacy_stream::source::StreamSource;

pub(super) fn require_owner(
    request: &AssociationRequest<'_>,
    source: StreamSource,
) -> Result<(), FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    match (source, request.owner) {
        (StreamSource::Closed(original), Some(owner)) => {
            if !owner.is_current(request.memory)?
                || !owner.closed_version().same_job_source(&original)
            {
                return Err(invalid());
            }
        }
        (StreamSource::Active(_), None) => {}
        _ => return Err(invalid()),
    }
    Ok(())
}
