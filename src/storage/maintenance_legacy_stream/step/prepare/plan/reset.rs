use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_admission::PreparedPrivateMetadata;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_stream::step::prepare::plan::{
    Outcome, PlannedEffect, StreamEffect,
};
use crate::storage::maintenance_legacy_stream::{
    protocol::header::{extent::StreamExtent, intent::StreamIntent},
    replay::chain::validate_prefix,
};

pub(super) fn begin(
    intent: &mut StreamIntent,
    context: [u8; 32],
    extent: StreamExtent,
    metadata: &PreparedPrivateMetadata,
    memory: &CleanupMemory,
) -> Result<PlannedEffect, FixedControlError> {
    if !intent.done() {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    validate_prefix(metadata, context, extent, memory)?;
    intent.begin_reset();
    Ok(PlannedEffect {
        effect: StreamEffect::None,
        outcome: Outcome::Intent,
    })
}

pub(super) fn finish(
    intent: &StreamIntent,
    context: [u8; 32],
    extent: StreamExtent,
    metadata: &PreparedPrivateMetadata,
    memory: &CleanupMemory,
) -> Result<PlannedEffect, FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    if !intent.resetting() {
        return Err(invalid());
    }
    let effect = if metadata.stream_len() == extent.physical.offset {
        validate_prefix(metadata, context, extent, memory)?;
        StreamEffect::Reset {
            offset: extent.physical.offset,
        }
    } else if metadata.stream_len() == 0 {
        StreamEffect::None
    } else {
        return Err(invalid());
    };
    Ok(PlannedEffect {
        effect,
        outcome: Outcome::Reset,
    })
}
