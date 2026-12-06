use crate::error::NativeError;
use crate::storage::locks::file_identity;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::generation_gate::gate::load::load_gate;
use crate::storage::maintenance::lifecycle::generation_gate::gate::names::lock::START_GATE;
use crate::storage::maintenance::lifecycle::generation_gate::startup::guard::GenerationStartupGuard;

pub(super) fn verify(guard: &GenerationStartupGuard) -> Result<(), NativeError> {
    let memory = CleanupMemory::new(64 * 1024)
        .map_err(|_| NativeError::InvalidInput("generation_startup_memory".into()))?;
    let current = load_gate(&guard.location.root, &memory, None)?
        .ok_or_else(|| NativeError::InvalidInput("generation_startup_gate_missing".into()))?;
    if current.binding != guard.location.binding.binding
        || current.gate != guard.location.binding.gate
        || file_identity(&guard.location.root.open_readonly_file(START_GATE)?)?
            != file_identity(guard.gate.file())?
    {
        return Err(NativeError::InvalidInput(
            "generation_startup_gate_replaced".into(),
        ));
    }
    Ok(())
}
