pub(super) mod observed;
mod resume;
mod work;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::association::SelectedBackupAssociationState;
use crate::storage::maintenance::legacy::stream::step::metadata::box_source;
use {
    crate::storage::maintenance::legacy::stream::association::context::AssociationRequest,
    crate::storage::maintenance::legacy::stream::association::source,
    crate::storage::maintenance::legacy::stream::association::source::files::SourceFiles,
    crate::storage::maintenance::legacy::stream::association::state::result::AssociationSourceProgress,
};

#[inline(never)]
pub(crate) fn prepare_association_source(
    request: AssociationRequest<'_>,
    mut inputs: Option<SourceFiles>,
    state: &mut SelectedBackupAssociationState,
) -> Result<AssociationSourceProgress, FixedControlError> {
    let scope = request.origin()?;
    let _floor = request
        .memory
        .reserve(65536)
        .map_err(FixedControlError::Resource)?;
    request.require_running()?;
    let source = source::observe(&request, inputs.as_ref(), state)?;
    let metadata = box_source(request.target, &scope, request.memory)?;
    let observed = observed::read(
        metadata,
        scope,
        source,
        request.scope.backup.is_some(),
        request.memory,
    )?;
    if resume::reset_complete(state, observed.source.digest())? {
        return work::take_completed(state);
    }
    resume::retain_job(&request, &observed, &mut inputs, state)?;
    work::run(&request, observed, state)
}
