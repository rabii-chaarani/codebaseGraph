use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::MemoryBox;
use crate::storage::maintenance_generations::{prepare_exact_generation, PreparedGeneration};

use super::super::super::errors::generation::generation_error;
use super::Planner;

impl Planner<'_> {
    pub(in crate::storage::maintenance_generation_engine::plan) fn prepare_exact(
        &self,
        generation: &[u8],
    ) -> Result<MemoryBox<PreparedGeneration>, FixedControlError> {
        prepare_exact_generation(
            self.target,
            self.domain,
            self.expected,
            generation,
            0,
            self.memory,
            self.cancel,
        )
        .map_err(generation_error)
    }
}
