use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_admission::{prepare_target_binding, PreparedTargetBinding};
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_candidate::{CandidateError, CandidateReport};
use crate::storage::maintenance_scheduler::DriverError;

use super::MaintenanceController;

impl<A> MaintenanceController<A> {
    pub(super) fn refresh_binding(&mut self, memory: &CleanupMemory) -> Result<(), DriverError> {
        let current = self
            .binding
            .as_mut()
            .is_some_and(|binding| binding.is_current().unwrap_or(false));
        if !current {
            self.preparation.clear();
            self.binding = None;
            let witness = prepare_controller_binding(self.target.target(), memory)
                .map_err(|_| self.failed(CandidateError::Stale))?;
            self.binding = Some(witness);
            self.observer.update(|observation| {
                observation.binding = self.current_binding();
                observation.legacy_binding = self
                    .binding
                    .as_ref()
                    .is_some_and(|binding| binding.is_legacy());
                observation.measurement = None;
                observation.observed_at_unix_ms = None;
                observation.report = CandidateReport::default();
            });
        }
        Ok(())
    }
}

#[inline(never)]
fn prepare_controller_binding(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedTargetBinding>, FixedControlError> {
    let binding = prepare_target_binding(target, memory)?;
    MemoryBox::new(binding, memory).map_err(FixedControlError::Resource)
}
