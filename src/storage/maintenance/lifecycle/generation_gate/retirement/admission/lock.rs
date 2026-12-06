use crate::error::NativeError;
use crate::storage::locks::{
    file_identity, FileIdentity, FixedLockedFile, LockMode, RootedDirectory,
};

use crate::storage::maintenance::lifecycle::generation_gate::files::exact::exact;
use crate::storage::maintenance::lifecycle::generation_gate::gate::names::lock::START_GATE;

pub(super) fn verified(
    root: &RootedDirectory,
    expected: FileIdentity,
    header: &[u8; 72],
) -> Result<FixedLockedFile, NativeError> {
    let file = root.open_readonly_file(START_GATE)?;
    if file_identity(&file)? != expected {
        return Err(NativeError::InvalidInput("generation_gate_replaced".into()));
    }
    let lock = FixedLockedFile::try_lock(file, LockMode::Exclusive)
        .map_err(|_| NativeError::InvalidInput("generation_gate_lock_invalid".into()))?
        .ok_or_else(|| NativeError::InvalidInput("generation_gate_busy".into()))?;
    if &exact::<72>(lock.file())? != header {
        return Err(NativeError::InvalidInput(
            "generation_gate_incarnation_changed".into(),
        ));
    }
    Ok(lock)
}
