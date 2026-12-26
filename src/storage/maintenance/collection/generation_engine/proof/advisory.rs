use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::lifecycle::generations::leaf::PreparedGeneration;
mod encode;

pub(in crate::storage::maintenance::collection::generation_engine) struct ExactProof(
    MemoryBox<PreparedGeneration>,
);

impl ExactProof {
    pub(in crate::storage::maintenance::collection::generation_engine) fn new(
        prepared: MemoryBox<PreparedGeneration>,
    ) -> Self {
        Self(prepared)
    }
}
