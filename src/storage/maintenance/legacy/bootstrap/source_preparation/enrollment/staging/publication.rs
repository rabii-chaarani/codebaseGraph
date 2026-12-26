mod record;

use super::Request;
use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::CleanupMemory,
        legacy::{bootstrap::PreparedLegacyStagingScope, guard::PreparedSourcePublication},
    },
};

pub(super) fn prepare(
    prepared: &mut PreparedLegacyStagingScope,
    request: Option<Request>,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let Some(observed) = super::super::phase::publishable(prepared.observation.as_ref().unwrap())
    else {
        return Ok(());
    };
    let after = record::prepare(prepared, observed.record, request)?;
    prepared.publication = Some(PreparedSourcePublication::prepare(
        observed.binding,
        observed.commit,
        after,
        memory,
    )?);
    Ok(())
}
