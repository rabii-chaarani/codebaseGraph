mod payload;

use super::PreparedLegacyScope;
use crate::storage::locks::{
    FileIdentity, FixedControlError as Error, FixedControlProblem as Problem,
};
use crate::storage::maintenance::legacy::guard::{invalid, LegacyPhase, LegacyScopeKind, Record};

pub(super) fn verify(
    prepared: &PreparedLegacyScope,
    (artifact, member): (FileIdentity, FileIdentity),
    cohort: bool,
    record: &Record,
) -> Result<(), Error> {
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
