use super::super::time::controller_unix_ms;
use super::{ControllerObservation, MaintenanceObserver};

impl std::fmt::Debug for MaintenanceObserver {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MaintenanceObserver")
            .finish_non_exhaustive()
    }
}
impl MaintenanceObserver {
    pub(crate) fn snapshot(&self) -> ControllerObservation {
        *self
            .state
            .current
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }
    pub(in crate::storage::maintenance) fn update(
        &self,
        update: impl FnOnce(&mut ControllerObservation),
    ) {
        update(
            &mut self
                .state
                .current
                .lock()
                .unwrap_or_else(|error| error.into_inner()),
        );
    }

    pub(in crate::storage::maintenance) fn record_completion(&self) {
        self.update(|observation| {
            observation.attempt_finished_at_unix_ms = Some(controller_unix_ms());
        });
    }
}
