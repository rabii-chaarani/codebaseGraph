use crate::error::NativeError;
use crate::storage::locks::{
    file_identity, read_coordination_incarnation, FileIdentity, FixedLockedFile, LockMode,
    RootedDirectory,
};
use crate::storage::maintenance::lifecycle::generation_gate::gate::names::lock::START_GATE;

pub(super) fn shared(
    root: &RootedDirectory,
    expected: FileIdentity,
    nonce: [u8; 32],
) -> Result<FixedLockedFile, NativeError> {
    let file = root.open_readonly_file(START_GATE)?;
    if file_identity(&file)? != expected {
        return Err(NativeError::InvalidInput(
            "generation_startup_gate_changed".into(),
        ));
    }
    let gate = FixedLockedFile::try_lock(file, LockMode::Shared)
        .map_err(|_| NativeError::InvalidInput("generation_startup_gate_unavailable".into()))?
        .ok_or_else(|| NativeError::InvalidInput("generation_startup_gate_busy".into()))?;
    if read_coordination_incarnation(gate.file())? != Some(nonce) {
        return Err(NativeError::InvalidInput(
            "generation_startup_incarnation_changed".into(),
        ));
    }
    Ok(gate)
}
