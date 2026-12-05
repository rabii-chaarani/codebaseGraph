use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_budget::{CleanupMemory, MutationGrant};
use crate::storage::maintenance_legacy_bootstrap::PreparedLegacyScope;
use crate::storage::maintenance_legacy_guard::{invalid, LegacyScopeKind};

pub(super) fn ready(
    prepared: &mut PreparedLegacyScope,
    automatic: bool,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    if automatic && prepared.location.kind != LegacyScopeKind::DefaultDirect {
        return Err(invalid(Problem::Changed));
    }
    if prepared.publication_recovery_pending() {
        prepared.recover_publication(None, grant, memory)?;
        prepared.enrollment_waiting = true;
        return Err(invalid(Problem::Busy));
    }
    Ok(())
}
