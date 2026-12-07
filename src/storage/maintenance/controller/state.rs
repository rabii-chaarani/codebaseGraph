use {
    crate::storage::maintenance::collection::candidate::CandidateError,
    crate::storage::maintenance::collection::candidate::CandidatePreparationState,
};
use {
    crate::storage::maintenance::collection::scheduler::DriverError,
    crate::storage::maintenance::collection::scheduler::TargetBinding,
};

use super::{AccountedMaintenanceTarget, MaintenanceController, MaintenanceObserver};

impl<A> MaintenanceController<A> {
    pub(in crate::storage::maintenance) fn new(
        target: AccountedMaintenanceTarget,
        observer: MaintenanceObserver,
        admission: A,
    ) -> Self {
        Self {
            target,
            observer,
            last_advance: None,
            _admission: admission,
            preparation: CandidatePreparationState::default(),
            binding: None,
        }
    }
    pub(super) fn failed(&self, error: CandidateError) -> DriverError {
        self.observer.update(|observation| {
            observation.error = Some(error);
            observation.report.pending = true;
            observation.report.observations_complete = false;
        });
        match error {
            CandidateError::ResourceLimit => DriverError::ResourceLimit,
            _ => DriverError::Preparation,
        }
    }

    pub(super) fn current_binding(&self) -> Option<TargetBinding> {
        self.binding
            .as_ref()
            .map(|binding| TargetBinding(binding.digest()))
    }
}
