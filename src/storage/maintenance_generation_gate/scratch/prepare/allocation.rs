use crate::error::NativeError;
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_generation_gate::receipts::evidence::RemovalEvidence;
use crate::storage::maintenance_generation_gate::scratch::prepare::frames::source::Source;
use crate::storage::maintenance_generation_gate::scratch::RemovalScratch;

macro_rules! field {
    ($pointer:ident, $name:ident, $value:expr) => {
        std::ptr::addr_of_mut!((*$pointer).$name).write($value)
    };
}

mod buffers;
mod proof;

pub(super) fn allocate(
    source: &Source,
    evidence: RemovalEvidence<'_>,
    memory: &CleanupMemory,
) -> Result<MemoryBox<RemovalScratch>, NativeError> {
    let mut allocation = MemoryBox::<RemovalScratch>::new_uninit(memory)
        .map_err(|_| NativeError::InvalidInput("generation_removal_memory".into()))?;
    let pointer = allocation.as_mut_ptr();
    // SAFETY: the charged allocation has the exact RemovalScratch layout.
    // Every field is initialized exactly once before assuming initialization.
    unsafe {
        proof::initialize(pointer, source, evidence);
        buffers::initialize(pointer);
    }
    // SAFETY: all fields have their initialized values after the block above.
    Ok(unsafe { allocation.assume_init() })
}
