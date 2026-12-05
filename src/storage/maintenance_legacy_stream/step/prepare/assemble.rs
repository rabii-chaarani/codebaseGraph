use super::{box_step, control::Input, initial, plan};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::MemoryBox;
use crate::storage::maintenance_legacy_stream::step::{
    action::LegacyStreamAction, owned::PreparedLegacyStreamStep,
};

#[inline(never)]
pub(super) fn assemble(
    input: Input<'_>,
    action: LegacyStreamAction,
) -> Result<MemoryBox<PreparedLegacyStreamStep>, FixedControlError> {
    let mut header = initial::read_or_start(&input.metadata, input.scope, &action)?;
    let plan = plan::for_action(&mut header, &input.metadata, action, input.memory)?;
    box_step::finish(input, header, plan)
}
