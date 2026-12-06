use super::{
    control::{box_control, Input},
    plan::PlannedEffect,
};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MemoryBox;
use {
    crate::storage::maintenance::legacy::stream::protocol::header::geometry::HEADER_BYTES,
    crate::storage::maintenance::legacy::stream::protocol::header::record::LegacyStreamHeader,
};
use {
    crate::storage::maintenance::legacy::stream::step::owned::PreparedLegacyStreamStep,
    crate::storage::maintenance::legacy::stream::step::result::Outcome,
};

pub(super) fn finish(
    input: Input<'_>,
    header: LegacyStreamHeader,
    plan: PlannedEffect,
) -> Result<MemoryBox<PreparedLegacyStreamStep>, FixedControlError> {
    let mut image = [0; HEADER_BYTES];
    header.encode(&mut image);
    let reset = plan.outcome == Outcome::Reset;
    let payload = if reset {
        &header.cursor[..]
    } else {
        &image[..]
    };
    let control = box_control(input.scope, input.before, payload, input.memory)?;
    MemoryBox::new(
        PreparedLegacyStreamStep {
            metadata: input.metadata,
            control,
            effect: plan.effect,
            header: (!reset).then_some(header),
            outcome: Some(plan.outcome),
            _floor: input.floor,
        },
        input.memory,
    )
    .map_err(FixedControlError::Resource)
}
