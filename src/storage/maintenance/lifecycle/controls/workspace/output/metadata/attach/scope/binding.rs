use super::{
    ControlName, FreshLifecycleFile, NativeError, WorkspaceOutputBinding, WorkspaceOutputLease,
};
use crate::storage::locks::{file_identity, path_identity, set_created_file_nonce};
use crate::storage::maintenance::lifecycle::controls::invalid_control_io;
use crate::storage::maintenance::lifecycle::controls::workspace::output::creation::binding;

pub(super) fn create(
    fresh: &FreshLifecycleFile,
    scope: &WorkspaceOutputLease,
    original: ControlName,
) -> Result<Option<WorkspaceOutputBinding>, NativeError> {
    let mut operation = [0; 32];
    if getrandom::fill(&mut operation).is_err()
        || set_created_file_nonce(fresh.file(), &operation).is_err()
    {
        return Ok(None);
    }
    let parent = path_identity(fresh.path().parent().ok_or_else(invalid_control_io)?)?;
    let output = file_identity(fresh.file())?;
    Ok(Some(binding::created(
        &scope.binding,
        parent,
        output,
        operation,
        original.as_bytes(),
    )))
}
