mod append;
mod finish;
mod reset;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_admission::PreparedPrivateMetadata;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_stream::step::{
    owned::effect::StreamEffect, result::Outcome,
};
use crate::storage::maintenance_legacy_stream::{
    protocol::header::record::LegacyStreamHeader, step::action::LegacyStreamAction,
};

pub(super) struct PlannedEffect {
    pub(super) effect: StreamEffect,
    pub(super) outcome: Outcome,
}

pub(super) fn for_action(
    header: &mut LegacyStreamHeader,
    metadata: &PreparedPrivateMetadata,
    action: LegacyStreamAction,
    memory: &CleanupMemory,
) -> Result<PlannedEffect, FixedControlError> {
    let extent = header.extent;
    let context = header.identity.context;
    match action {
        LegacyStreamAction::Start { .. } | LegacyStreamAction::StartActive { .. } => {
            Ok(PlannedEffect {
                effect: StreamEffect::None,
                outcome: Outcome::Data,
            })
        }
        LegacyStreamAction::BeginAppend(frame) => {
            append::begin(header, frame.link(), frame.content())
        }
        LegacyStreamAction::FinishAppend(frame) => {
            append::finish(header, metadata.stream_len(), frame)
        }
        LegacyStreamAction::Done => finish::mark_done(&mut header.intent, extent.fully_committed()),
        LegacyStreamAction::BeginReset => {
            reset::begin(&mut header.intent, context, extent, metadata, memory)
        }
        LegacyStreamAction::FinishReset => {
            reset::finish(&header.intent, context, extent, metadata, memory)
        }
    }
}
