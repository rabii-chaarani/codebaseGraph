use super::binding::WorkspaceBinding;
use crate::error::NativeError;
use crate::storage::locks::{encode_coordination_incarnation, file_identity, FixedLockedFile};
use crate::storage::maintenance::lifecycle::controls::invalid_control_io;

pub(super) fn matches(
    writers: &FixedLockedFile,
    scope: &WorkspaceBinding,
) -> Result<bool, NativeError> {
    Ok(file_identity(writers.file())? == scope.writers
        && writers
            .matches_fixed_header(&encode_coordination_incarnation(scope.nonce))
            .map_err(|_| invalid_control_io())?)
}
