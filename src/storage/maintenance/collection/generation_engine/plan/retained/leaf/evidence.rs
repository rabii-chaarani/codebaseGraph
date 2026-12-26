use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::lifecycle::generations::leaf::PreparedGeneration;
use crate::storage::maintenance::lifecycle::generations::GENERATION_PROOF_BYTES;
use {
    crate::storage::maintenance::lifecycle::generations::leaf::resume::prepare_generation_detached,
    crate::storage::maintenance::lifecycle::generations::leaf::resume::prepare_generation_resume,
};

use super::super::super::super::errors::generation::generation_error;
use super::super::super::context::Planner;

impl Planner<'_> {
    pub(in crate::storage::maintenance::collection::generation_engine::plan::retained::leaf) fn prepare_leaf_evidence(
        &self,
        selected: usize,
        proof: &[u8; GENERATION_PROOF_BYTES],
        tombstone: Option<[u8; 73]>,
    ) -> Result<MemoryBox<PreparedGeneration>, FixedControlError> {
        match tombstone {
            Some(tombstone) => self.prepare_detached(selected, proof, tombstone),
            None => prepare_generation_resume(
                self.target,
                self.domain,
                proof,
                selected,
                self.memory,
                self.cancel,
            )
            .map_err(generation_error),
        }
    }

    fn prepare_detached(
        &self,
        selected: usize,
        proof: &[u8; GENERATION_PROOF_BYTES],
        tombstone: [u8; 73],
    ) -> Result<MemoryBox<PreparedGeneration>, FixedControlError> {
        prepare_generation_detached(
            self.target,
            self.domain,
            proof,
            selected,
            tombstone,
            self.memory,
            self.cancel,
        )
        .map_err(generation_error)
    }
}
