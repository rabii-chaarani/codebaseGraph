use super::{FixedControlError, MutationGrant, PreparedLegacyScope};
use crate::storage::maintenance_legacy_bootstrap::checked_entry;
use crate::storage::maintenance_legacy_guard::{LegacyPhase, LegacyScopeKind, Record};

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
