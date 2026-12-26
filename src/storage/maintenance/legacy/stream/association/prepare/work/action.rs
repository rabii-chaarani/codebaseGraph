mod frame;
mod start;

use crate::storage::maintenance::legacy::stream::association::prepare::observed::Observed;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::stream::association::state::AssociationTransportState;
use crate::storage::maintenance::legacy::stream::protocol::header::identity;
use crate::storage::maintenance::legacy::stream::step::action::LegacyStreamAction;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

#[inline(never)]
pub(super) fn next(
    observed: &Observed,
    transport: Option<&AssociationTransportState>,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<LegacyStreamAction>>, FixedControlError> {
    let transport = transport.ok_or(FixedControlError::Invalid(
        FixedControlProblem::InvalidRecord,
    ))?;
    let action = match observed.state.as_deref() {
        None => LegacyStreamAction::start(
            start::cursor(&observed.metadata, &observed.scope)?.encode(),
            identity::association(observed.source, transport.context),
            memory,
        )?,
        Some(state) if transport.has_completed() => {
            if state.intent.resetting() {
                LegacyStreamAction::FinishReset
            } else if state.intent.done() {
                LegacyStreamAction::BeginReset
            } else {
                LegacyStreamAction::Done
            }
        }
        Some(state) if transport.pending.is_some() => frame::prepare(state, transport, memory)?,
        _ => return Ok(None),
    };
    MemoryBox::new(action, memory)
        .map(Some)
        .map_err(FixedControlError::Resource)
}
