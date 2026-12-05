pub(super) mod files;
mod fresh;
mod parked;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_legacy_association::SelectedBackupAssociationState;
use crate::storage::maintenance_legacy_stream::association::context::AssociationRequest;
use crate::storage::maintenance_legacy_stream::source::StreamSource;
use files::SourceFiles;

#[inline(never)]
pub(super) fn observe(
    request: &AssociationRequest<'_>,
    inputs: Option<&SourceFiles>,
    state: &mut SelectedBackupAssociationState,
) -> Result<StreamSource, FixedControlError> {
    match inputs {
        Some(files) => fresh::observe(&request.scope, files, request.memory),
        None => parked::check(&request.scope, state, request.memory, request.cancel)
            .map(|transport| transport.source),
    }
}
