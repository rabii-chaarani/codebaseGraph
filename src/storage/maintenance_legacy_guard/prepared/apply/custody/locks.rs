use super::super::super::super::super::locks::{
    FileIdentity, FixedControlError, FixedLockedFile, LockMode,
};
use super::super::super::super::source_file::identity;

pub(super) fn match_binding(
    gate_identity: FileIdentity,
    owner_identity: FileIdentity,
    gate: &FixedLockedFile,
    owner: &FixedLockedFile,
) -> Result<bool, FixedControlError> {
    Ok(gate.mode() == LockMode::Exclusive
        && owner.mode() == LockMode::Exclusive
        && identity(gate.file())? == gate_identity
        && identity(owner.file())? == owner_identity)
}
