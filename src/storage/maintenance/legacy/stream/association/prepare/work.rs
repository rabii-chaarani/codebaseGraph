mod action;
mod apply;
mod completion;

pub(super) use completion::take as take_completed;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::association::SelectedBackupAssociationState;
use crate::storage::maintenance::legacy::stream::association::prepare::observed::Observed;
use {
    crate::storage::maintenance::legacy::stream::association::context::AssociationRequest,
    crate::storage::maintenance::legacy::stream::association::producer,
    crate::storage::maintenance::legacy::stream::association::state::result::AssociationSourceProgress,
};

#[inline(never)]
pub(super) fn run(
    request: &AssociationRequest<'_>,
    observed: Observed,
    state: &mut SelectedBackupAssociationState,
) -> Result<AssociationSourceProgress, FixedControlError> {
    let mut advanced = false;
    loop {
        if completion::ready(&observed, state, request.scope.backup.is_some()) {
            return take_completed(state);
        }
        if let Some(action) = action::next(&observed, state.transport.as_ref(), request.memory)? {
            return apply::step(request, observed, action);
        }
        if advanced {
            return Ok(AssociationSourceProgress::Pending);
        }
        // Persist this callback's certificate or completed seal before shutdown.
        producer::advance(request, &observed, state)?;
        advanced = true;
    }
}
