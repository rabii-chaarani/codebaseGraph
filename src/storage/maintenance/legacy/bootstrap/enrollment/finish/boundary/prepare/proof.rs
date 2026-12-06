use super::PreparedLegacyScope;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::collection::budget::MutationGrant;
use {
    crate::storage::maintenance::legacy::bootstrap::enrollment::permission::claim::Claim,
    crate::storage::maintenance::legacy::bootstrap::enrollment::settlement::confirmation::before_close,
};
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyPhase,
    crate::storage::maintenance::legacy::guard::LegacyScopeKind,
    crate::storage::maintenance::legacy::guard::Record,
};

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
