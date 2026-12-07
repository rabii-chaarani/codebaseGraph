mod payload;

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
    (artifact, member): (FileIdentity, FileIdentity),
    cohort: bool,
    record: &Record,
) -> Result<(), FixedControlError> {
    if prepared.location.kind == LegacyScopeKind::ManagedAdministration
        || record.phase == LegacyPhase::Active
        || cohort && record.phase == LegacyPhase::Removed
    {
        return Ok(());
    }
    if record.cache != artifact || record.member != member {
        return Err(invalid(Problem::Changed));
    }
    if record.phase != LegacyPhase::Retiring {
        payload::verify(prepared, record)?;
    }
    Ok(())
}
