mod record;

use super::Request;
use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::CleanupMemory,
        legacy::{
            bootstrap::PreparedLegacyStagingScope,
            guard::{LegacyPhase, PreparedSourcePublication},
        },
    },
};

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
