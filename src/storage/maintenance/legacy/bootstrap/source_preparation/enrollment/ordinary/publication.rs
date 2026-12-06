mod record;

use super::request::Request;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;
use {
    crate::storage::maintenance::legacy::guard::LegacyPhase,
    crate::storage::maintenance::legacy::guard::PreparedSourcePublication,
};

pub(super) fn prepare(
    prepared: &mut PreparedLegacyScope,
    request: Option<&Request>,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let observed = &prepared.observation.as_ref().unwrap().observed;
    if !matches!(
        observed.record.phase,
        LegacyPhase::Active | LegacyPhase::Removed
    ) {
        return Ok(());
    }
    let Some(root_use) = prepared.captured.entries[9].stamp else {
        return Ok(());
    };
    let after = record::prepare(prepared, observed, root_use.identity(), request)?;
    prepared.publication = Some(PreparedSourcePublication::prepare(
        observed.binding,
        observed.commit,
        after,
        memory,
    )?);
    Ok(())
}
