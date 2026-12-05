mod frame;
mod start;

use crate::storage::maintenance_legacy_stream::association::prepare::observed::Observed;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_legacy_stream::association::state::AssociationTransportState;
use crate::storage::maintenance_legacy_stream::protocol::header::identity;
use crate::storage::maintenance_legacy_stream::step::action::LegacyStreamAction;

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
        ),
        Some(state) if transport.has_completed() => {
            cleanup(state.intent.resetting(), state.intent.done())
        }
        Some(state) if transport.pending.is_some() => frame::prepare(state, transport, memory)?,
        _ => return Ok(None),
    };
    MemoryBox::new(action, memory)
        .map(Some)
        .map_err(FixedControlError::Resource)
}

fn cleanup(resetting: bool, done: bool) -> LegacyStreamAction {
    if resetting {
        LegacyStreamAction::FinishReset
    } else if done {
        LegacyStreamAction::BeginReset
    } else {
        LegacyStreamAction::Done
    }
}
