mod frame;
mod start;

use crate::storage::maintenance_legacy_stream::association::prepare::observed::Observed;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_legacy_stream::association::state::AssociationTransportState;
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
    let action = match observed.header.as_deref() {
        None => start::prepare(
            &observed.metadata,
            &observed.scope,
            observed.source,
            transport.context,
        )?,
        Some(header) if transport.has_completed() => cleanup(header.resetting(), header.done()),
        Some(header) if transport.pending.is_some() => frame::prepare(header, transport, memory)?,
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
