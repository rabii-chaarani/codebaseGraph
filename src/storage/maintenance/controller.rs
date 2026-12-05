use crate::storage::maintenance_admission::PreparedTargetBinding;
use crate::storage::maintenance_budget::MemoryBox;
use crate::storage::maintenance_candidate::{CandidateAdvance, CandidatePreparationState};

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
