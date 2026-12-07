use crate::storage::maintenance::collection::backup::{
    BackupPreparationState, CleanupMemory, MaintenanceTarget, PreparedTargetBinding,
    ReferenceDomain, ReferenceEpoch,
};

use super::{run, Outcome, Request};

/// Prepare source association and checksums before entering the mutation permit.
/// The record is recoverable intent, never an origin receipt for old bytes.
#[inline(never)]
pub(crate) fn prepare_work(
    target: &MaintenanceTarget,
    _binding: &PreparedTargetBinding,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    state: &mut BackupPreparationState,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Outcome {
    run::run(
        &Request {
            target,
            domain,
            expected,
            memory,
            cancel,
        },
        state,
    )
}
