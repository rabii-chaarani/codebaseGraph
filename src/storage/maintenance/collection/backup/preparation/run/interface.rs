use crate::storage::maintenance::collection::backup::{
    BackupPreparationState, CleanupMemory, MaintenanceTarget, PreparedTargetBinding,
    ReferenceDomain, ReferenceEpoch,
};

use super::super::{Outcome, Request};
use super::run;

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
    run(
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
