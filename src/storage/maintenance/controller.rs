use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding;
use {
    crate::storage::maintenance::collection::candidate::CandidateAdvance,
    crate::storage::maintenance::collection::candidate::CandidatePreparationState,
};

use super::observer::MaintenanceObserver;
use super::target::AccountedMaintenanceTarget;

mod driver;
mod mutation;
mod preparation;
mod state;

pub(super) struct MaintenanceController<A> {
    target: AccountedMaintenanceTarget,
    observer: MaintenanceObserver,
    last_advance: Option<CandidateAdvance>,
    _admission: A,
    preparation: CandidatePreparationState,
    binding: Option<MemoryBox<PreparedTargetBinding>>,
}
