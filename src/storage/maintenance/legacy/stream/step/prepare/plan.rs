mod append;
mod finish;
mod reset;

use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::CleanupMemory,
        legacy::stream::{
            protocol::state::StreamState,
            step::{action::LegacyStreamAction, owned::effect::StreamEffect, result::Outcome},
        },
        lifecycle::admission::PreparedPrivateMetadata,
    },
};

pub(super) struct PlannedEffect {
    pub(super) effect: StreamEffect,
    pub(super) outcome: Outcome,
}

pub(super) fn for_action(
    state: &mut StreamState,
    metadata: &PreparedPrivateMetadata,
    action: LegacyStreamAction,
    memory: &CleanupMemory,
) -> Result<PlannedEffect, FixedControlError> {
    let extent = state.extent;
    let context = state.identity.context;
    match action {
        LegacyStreamAction::Start(_) => Ok(PlannedEffect {
            effect: StreamEffect::None,
            outcome: Outcome::Data,
        }),
        LegacyStreamAction::BeginAppend(frame) => {
            append::begin(state, frame.link(), frame.content())
        }
        LegacyStreamAction::FinishAppend(frame) => {
            append::finish(state, metadata.stream_len(), frame)
        }
        LegacyStreamAction::Done => finish::mark_done(&mut state.intent, extent.fully_committed()),
        LegacyStreamAction::BeginReset => {
            reset::begin(&mut state.intent, context, extent, metadata, memory)
        }
        LegacyStreamAction::FinishReset => {
            reset::finish(&state.intent, context, extent, metadata, memory)
        }
    }
}
