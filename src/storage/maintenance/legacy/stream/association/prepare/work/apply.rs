use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::legacy::stream::association::context::AssociationRequest;
use crate::storage::maintenance::legacy::stream::association::prepare::observed::Observed;
use crate::storage::maintenance::legacy::stream::association::state::result::AssociationSourceProgress;
use {
    crate::storage::maintenance::legacy::stream::step::action::LegacyStreamAction,
    crate::storage::maintenance::legacy::stream::step::prepare_legacy_stream_step,
};

#[inline(never)]
pub(super) fn step(
    request: &AssociationRequest<'_>,
    observed: Observed,
    action: MemoryBox<LegacyStreamAction>,
) -> Result<AssociationSourceProgress, FixedControlError> {
    drop(observed.metadata);
    prepare_legacy_stream_step(
        request.target,
        &observed.scope,
        action.into_inner(),
        request.memory,
    )
    .map(AssociationSourceProgress::Step)
}
