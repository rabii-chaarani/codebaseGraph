use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_generations::preparation::failure::PreparationError;
use crate::storage::maintenance_generations::preparation::{
    boxes::boxed_generation_invalidation, target::Preparation,
};
use crate::storage::maintenance_ownership::ReferenceDomain;

use super::super::selection::Selection;
use super::PreparedGeneration;

impl PreparedGeneration {
    pub(in crate::storage::maintenance_generations::leaf) fn allocate(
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
