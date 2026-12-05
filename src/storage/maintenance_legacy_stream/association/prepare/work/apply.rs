use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::MemoryBox;
use crate::storage::maintenance_legacy_stream::association::context::AssociationRequest;
use crate::storage::maintenance_legacy_stream::association::prepare::observed::Observed;
use crate::storage::maintenance_legacy_stream::association::state::result::AssociationSourceProgress;
use crate::storage::maintenance_legacy_stream::{
    step::action::LegacyStreamAction, step::prepare_legacy_stream_step,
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
