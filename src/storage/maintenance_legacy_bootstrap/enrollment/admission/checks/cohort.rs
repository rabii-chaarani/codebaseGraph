mod direct;

use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_bootstrap::{AcceptedLegacyRootCohort, PreparedLegacyScope};
use crate::storage::maintenance_legacy_guard::{invalid, LegacyScopeKind};

pub(super) fn require_current(
    prepared: &PreparedLegacyScope,
    cohort: Option<&AcceptedLegacyRootCohort>,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let Some(cohort) = cohort else {
        return Ok(());
    };
    let allowed = match prepared.location.kind {
        LegacyScopeKind::ManagedGeneration => cohort.matches(prepared, memory)?,
        LegacyScopeKind::DefaultDirect => direct::matches(prepared, cohort, memory)?,
        _ => false,
    };
    if !allowed {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
