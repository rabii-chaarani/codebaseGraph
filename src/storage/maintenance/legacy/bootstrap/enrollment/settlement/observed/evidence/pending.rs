mod evidence;

use super::PreparedLegacyScope;
use crate::storage::locks::{FileIdentity, FixedControlError, FixedControlProblem as Problem};
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyPhase,
    crate::storage::maintenance::legacy::guard::LegacyScopeKind,
    crate::storage::maintenance::legacy::guard::Record,
};

pub(super) fn verify(
    prepared: &PreparedLegacyScope,
    identities: (FileIdentity, FileIdentity),
    cohort_or_confirmation: bool,
    record: &Record,
) -> Result<(), FixedControlError> {
    if prepared.location.kind != LegacyScopeKind::ManagedAdministration
        && !cohort_or_confirmation
        && record.phase == LegacyPhase::Active
        && record.operator_pending
        && !evidence::matches(prepared, identities, record)
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
