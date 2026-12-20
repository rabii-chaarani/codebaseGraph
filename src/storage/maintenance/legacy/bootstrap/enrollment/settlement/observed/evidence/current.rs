mod payload;

use super::PreparedLegacyScope;
use crate::storage::locks;
use crate::storage::maintenance::legacy::guard::{invalid, LegacyPhase, LegacyScopeKind, Record};

pub(super) fn verify(
    prepared: &PreparedLegacyScope,
    (artifact, member): (locks::FileIdentity, locks::FileIdentity),
    cohort: bool,
    record: &Record,
) -> Result<(), locks::FixedControlError> {
    if prepared.location.kind == LegacyScopeKind::ManagedAdministration
        || record.phase == LegacyPhase::Active
        || cohort && record.phase == LegacyPhase::Removed
    {
        return Ok(());
    }
    if record.cache != artifact || record.member != member {
        return Err(invalid(locks::FixedControlProblem::Changed));
    }
    if record.phase != LegacyPhase::Retiring {
        payload::verify(prepared, record)?;
    }
    Ok(())
}
