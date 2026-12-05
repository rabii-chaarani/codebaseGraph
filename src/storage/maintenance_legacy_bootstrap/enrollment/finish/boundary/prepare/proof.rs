use super::PreparedLegacyScope;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_bootstrap::enrollment::{
    permission::claim::Claim, settlement::confirmation::before_close,
};
use crate::storage::maintenance_legacy_guard::{invalid, LegacyPhase, LegacyScopeKind, Record};

pub(super) fn verify(
    prepared: &mut PreparedLegacyScope,
    record: &Record,
    confirmation: Option<&Claim<'_>>,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let kind = prepared.location.kind;
    if kind == LegacyScopeKind::DefaultDirect && record.phase == LegacyPhase::Active {
        before_close(prepared, confirmation, grant)?;
    }
    if kind == LegacyScopeKind::ManagedAdministration
        && record.confirmation != prepared.captured.controls.cohort_scope
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
