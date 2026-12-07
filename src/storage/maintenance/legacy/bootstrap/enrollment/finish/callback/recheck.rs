use super::{FixedControlError, MutationGrant, PreparedLegacyScope};
use crate::storage::maintenance::legacy::bootstrap::checked_entry;
use {
    crate::storage::maintenance::legacy::guard::LegacyPhase,
    crate::storage::maintenance::legacy::guard::LegacyScopeKind,
    crate::storage::maintenance::legacy::guard::Record,
};

pub(super) fn verify(
    prepared: &mut PreparedLegacyScope,
    record: &Record,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let location = &prepared.location;
    if location.kind == LegacyScopeKind::ManagedAdministration
        || record.phase != LegacyPhase::Preparing
    {
        return Ok(());
    }
    let captured = &mut prepared.captured;
    let scratch = &mut captured.scratch;
    let database = checked_entry(&location.database, captured.entries[4], scratch, grant)?;
    record.database.unwrap().recheck(&database)?;
    drop(database);
    let manifest = checked_entry(&location.manifest, captured.entries[5], scratch, grant)?;
    record.manifest.unwrap().recheck(&manifest)?;
    Ok(())
}
