mod action;
mod apply;
mod completion;

pub(super) use completion::take as take_completed;

use crate::storage::{
    locks::FixedControlError,
    maintenance::legacy::{
        association::SelectedBackupAssociationState,
        stream::association::{
            context::AssociationRequest, prepare::observed::Observed, producer,
            state::result::AssociationSourceProgress,
        },
    },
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
