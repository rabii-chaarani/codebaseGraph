use super::Request;
use crate::storage::maintenance::collection::backup::{
    fixed_issue, select_missing_backup, BackupAddress, BackupPreparationState, FixedControlError,
    RootedDirectory,
};
use crate::storage::maintenance::MaintenanceCursor;

pub(super) fn select(
    request: &Request<'_>,
    state: &mut BackupPreparationState,
    root: &RootedDirectory,
    cursor: &MaintenanceCursor,
) -> Result<Option<BackupAddress>, FixedControlError> {
    if let Some(address) = state.address {
        return Ok(Some(address));
    }
    let address =
        select_missing_backup(root, cursor, request.memory, request.cancel).map_err(fixed_issue)?;
    state.address = address;
    Ok(address)
}
