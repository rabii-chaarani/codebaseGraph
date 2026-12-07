use crate::storage::maintenance::collection::backup::{
    fixed_issue, open_current_source, BackupAddress, BackupPreparationState, FixedControlError,
    RootedDirectory,
};

use super::Request;
use crate::storage::maintenance::legacy::stream::association::{
    prepare_association_source, AssociationSourceProgress,
};

mod plan;

#[inline(never)]
pub(super) fn prepare(
    request: &Request<'_>,
    state: &mut BackupPreparationState,
    root: RootedDirectory,
    address: BackupAddress,
) -> Result<AssociationSourceProgress, FixedControlError> {
    let association = plan::request(request, address);
    let files = if state.selected.needs_source_handles() {
        let (database, manifest) =
            open_current_source(request.target, request.memory).map_err(fixed_issue)?;
        Some((database, manifest, root))
    } else {
        drop(root);
        None
    };
    prepare_association_source(association, files, &mut state.selected)
}
