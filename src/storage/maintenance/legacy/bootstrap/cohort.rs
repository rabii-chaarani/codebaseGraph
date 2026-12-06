mod controls;
mod observe;
mod receipts;
mod recheck;

pub(crate) use observe::observe_accepted_root_cohort_boxed;

use {
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};
use {
    crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource,
    crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding,
};

/// Only replay of genuine root-administration controls plus verified future-use
/// coverage constructs this capability. It carries no payload origin or finality.
pub(crate) struct AcceptedLegacyRootCohort {
    pub(super) target_binding: std::cell::RefCell<MemoryBox<PreparedTargetBinding>>,
    pub(super) operator_generation: u64,
    pub(super) scope: [u8; 32],
    pub(super) default_source: Option<LegacyConfirmationSource>,
    controls: controls::RootProof,
    receipts: receipts::ReceiptProof,
    _floor: MemoryReservation,
}
