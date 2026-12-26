mod finish;

pub(crate) use finish::finish_association_source_step;

mod error;

pub(super) use error::association_error;

mod progress;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::association::SelectedBackupAssociationState;
use crate::storage::maintenance::legacy::stream::association::context::AssociationRequest;
use crate::storage::maintenance::legacy::stream::association::prepare::observed::Observed;

#[inline(never)]
pub(super) fn advance(
    request: &AssociationRequest<'_>,
    observed: &Observed,
    state: &mut SelectedBackupAssociationState,
) -> Result<(), FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let transport = state.transport.as_mut().ok_or_else(invalid)?;
    let replay = observed.replay(transport.context, request.memory)?;
    // Catalog transitions validate no cache payload. Stop after one cache or
    // completion so the worker remains bounded per preparation callback.
    loop {
        request.require_running()?;
        let result = state
            .job
            .as_mut()
            .ok_or_else(invalid)?
            .advance_with_certificates(
                request.scope.domain,
                request.memory,
                request.cancel,
                &replay,
            )
            .map_err(association_error)?;
        request.require_current_owner()?;
        if progress::retain(result, &mut state.job, transport, request.memory)? {
            return Ok(());
        }
    }
}
