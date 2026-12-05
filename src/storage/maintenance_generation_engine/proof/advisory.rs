use crate::storage::maintenance_budget::MemoryBox;
use crate::storage::maintenance_generations::leaf::PreparedGeneration;
mod encode;

pub(in crate::storage::maintenance_generation_engine) struct ExactProof(
    MemoryBox<PreparedGeneration>,
);

impl ExactProof {
    pub(in crate::storage::maintenance_generation_engine) fn new(
        prepared: MemoryBox<PreparedGeneration>,
    ) -> Self {
        Self(prepared)
    }
}
