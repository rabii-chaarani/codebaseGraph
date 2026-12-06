mod record;

use super::Request;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_bootstrap::PreparedLegacyStagingScope;
use crate::storage::maintenance_legacy_guard::{LegacyPhase, PreparedSourcePublication};

pub(super) fn prepare(
    prepared: &mut PreparedLegacyStagingScope,
    request: Option<Request>,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let observed = &prepared.observation.as_ref().unwrap().observed;
    if !matches!(
        observed.record.phase,
        LegacyPhase::Active | LegacyPhase::Removed
    ) {
        return Ok(());
    }
    let after = record::prepare(prepared, observed.record, request)?;
    prepared.publication = Some(PreparedSourcePublication::prepare(
        observed.binding,
        observed.commit,
        after,
        memory,
    )?);
    Ok(())
}
