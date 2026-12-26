use super::{PreparedLegacyStagingScope, Request};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::bootstrap::source_preparation::enrollment::phase;
use crate::storage::maintenance::legacy::guard::Record;

pub(super) fn prepare(
    prepared: &PreparedLegacyStagingScope,
    mut after: Record,
    request: Option<Request>,
) -> Result<Record, FixedControlError> {
    let version = after.version;
    phase::prepare(&mut after, version)?;
    after.job = prepared.job;
    if let Some(request) = request {
        after.operator_generation = request.generation;
        after.confirmation = prepared.binding.digest();
    }
    Ok(after)
}
