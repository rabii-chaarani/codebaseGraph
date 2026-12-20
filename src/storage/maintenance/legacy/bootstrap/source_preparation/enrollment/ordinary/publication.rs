mod record;

use super::request::Request;
use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::CleanupMemory,
        legacy::{bootstrap::PreparedLegacyScope, guard::PreparedSourcePublication},
    },
};

pub(super) fn prepare(
    prepared: &mut PreparedLegacyScope,
    request: Option<&Request>,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let (Some(observed), Some(root_use)) = (
        super::super::phase::publishable(prepared.observation.as_ref().unwrap()),
        prepared.captured.entries[9].stamp,
    ) else {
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
