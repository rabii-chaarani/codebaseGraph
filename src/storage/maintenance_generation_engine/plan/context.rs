use super::super::proof::advisory::ExactProof;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_ownership::{ReferenceDomain, ReferenceEpoch};

mod exact;

/// Shares the reference epoch and memory account across one candidate preparation pass.
pub(super) struct Planner<'a> {
    pub(super) target: &'a MaintenanceTarget,
    pub(super) domain: &'a ReferenceDomain,
    pub(super) expected: &'a ReferenceEpoch,
    pub(super) memory: &'a CleanupMemory,
    pub(super) cancel: &'a dyn Fn() -> bool,
}

impl Planner<'_> {
    /// Keeps the candidate inventory charged while its proof is used to plan a control update.
    pub(in crate::storage::maintenance_generation_engine::plan) fn prepare_exact(
        &self,
        generation: &[u8],
    ) -> Result<ExactProof, FixedControlError> {
        exact::prepare(
            self.target,
            self.domain,
            self.expected,
            generation,
            self.memory,
            self.cancel,
        )
    }
}
