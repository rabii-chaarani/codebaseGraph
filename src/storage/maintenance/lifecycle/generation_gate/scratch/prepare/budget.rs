use crate::{
    error::NativeError,
    storage::maintenance::{
        collection::budget::{CleanupMemory, MemoryReservation},
        lifecycle::controls::{COMMIT_BYTES, INTENT_BYTES, SELECTOR_BYTES, SLOT_BYTES},
    },
};

use crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch;

pub(super) fn reserve(memory: &CleanupMemory) -> Result<MemoryReservation, NativeError> {
    memory
        .reserve(
            std::mem::size_of::<RemovalScratch>() * 2
                + SELECTOR_BYTES
                + SLOT_BYTES * 3
                + INTENT_BYTES
                + COMMIT_BYTES
                + 8192,
        )
        .map_err(|_| NativeError::InvalidInput("generation_removal_memory".into()))
}
