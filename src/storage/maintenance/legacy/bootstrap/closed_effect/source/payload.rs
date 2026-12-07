use super::super::super::{checked_entry, LegacySourceOwner, PreparedLegacyScope};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::collection::budget::MutationGrant;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyPhase,
};

pub(super) fn require_current(
    prepared: &mut PreparedLegacyScope,
    owner: &LegacySourceOwner,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    if owner.record.phase != LegacyPhase::Preparing {
        return Ok(());
    }
    let location = &prepared.location;
    let entries = &prepared.captured.entries;
    let scratch = &mut prepared.captured.scratch;
    let db = checked_entry(&location.database, entries[4], scratch, grant)?;
    owner
        .record
        .database
        .ok_or_else(|| invalid(Problem::Changed))?
        .recheck(&db)?;
    drop(db);
    let manifest = checked_entry(&location.manifest, entries[5], scratch, grant)?;
    owner
        .record
        .manifest
        .ok_or_else(|| invalid(Problem::Changed))?
        .recheck(&manifest)?;
    Ok(())
}
