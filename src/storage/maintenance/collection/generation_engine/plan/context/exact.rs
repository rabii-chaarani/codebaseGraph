use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::lifecycle::generations::leaf::exact::prepare_exact_generation;

use super::super::super::errors::generation::generation_error;
use super::super::super::proof::advisory::ExactProof;
use super::Planner;

impl Planner<'_> {
    /// Keeps the candidate inventory charged while its proof is used to plan a control update.
    pub(in crate::storage::maintenance::collection::generation_engine::plan) fn prepare_exact(
        &self,
        generation: &[u8],
    ) -> Result<ExactProof, FixedControlError> {
        prepare_exact_generation(
            self.target,
            self.domain,
            self.expected,
            generation,
            0,
            self.memory,
            self.cancel,
        )
        .map(ExactProof::new)
        .map_err(generation_error)
    }
}
