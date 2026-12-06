use crate::storage::maintenance::lifecycle::generations::preparation::failure::PreparationError;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::lifecycle::generations::preparation::boxes::boxed_generation_invalidation,
    crate::storage::maintenance::lifecycle::generations::preparation::target::Preparation,
};

use super::super::selection::Selection;
use super::PreparedGeneration;

impl PreparedGeneration {
    pub(in crate::storage::maintenance::lifecycle::generations::leaf) fn allocate(
        domain: &ReferenceDomain,
        prepared: Preparation,
        selection: Selection,
        memory: &CleanupMemory,
    ) -> Result<MemoryBox<Self>, PreparationError> {
        MemoryBox::new(
            Self {
                binding: prepared.binding,
                scoped: boxed_generation_invalidation(domain, memory)?,
                storage: prepared.storage,
                selection,
                _floor: prepared.floor,
            },
            memory,
        )
        .map_err(|_| PreparationError::Resource)
    }
}
