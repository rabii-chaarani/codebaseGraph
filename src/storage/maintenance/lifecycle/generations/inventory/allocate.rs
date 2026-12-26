use crate::storage::maintenance::lifecycle::generation_gate::receipts::archive::GenerationReceiptRefs;
use crate::storage::maintenance::lifecycle::generations::names::count::MAX_GENERATION_LEAVES;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

use super::GenerationInventory;

/// One charged inventory is initialized once and remains behind its owner
/// through every admitted callback. Keeping this construction in its own small
/// frame avoids debug builds multiplying whole-cohort copies on the worker.
#[inline(never)]
pub(in crate::storage::maintenance::lifecycle::generations) fn allocate_inventory(
    source_epoch: u64,
    receipts: GenerationReceiptRefs<'_>,
    memory: &CleanupMemory,
) -> Result<MemoryBox<GenerationInventory>, ResourceLimit> {
    let origin = receipts.origin;
    MemoryBox::new(
        GenerationInventory {
            source_epoch,
            managed: origin.managed,
            directory: origin.directory,
            generation_id: origin.generation,
            generation_len: origin.generation_len,
            leaves: [None; MAX_GENERATION_LEAVES],
            receipts: receipts.snapshot(),
        },
        memory,
    )
}
