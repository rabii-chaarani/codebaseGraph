use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;
use {
    crate::storage::maintenance::legacy::stream::protocol::header::extent::StreamExtent,
    crate::storage::maintenance::legacy::stream::protocol::header::intent::StreamIntent,
    crate::storage::maintenance::legacy::stream::replay::chain::validate_prefix,
};
use {
    crate::storage::maintenance::legacy::stream::step::prepare::plan::Outcome,
    crate::storage::maintenance::legacy::stream::step::prepare::plan::PlannedEffect,
    crate::storage::maintenance::legacy::stream::step::prepare::plan::StreamEffect,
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
