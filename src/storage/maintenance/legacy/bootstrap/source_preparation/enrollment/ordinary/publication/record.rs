use crate::storage::maintenance::legacy::bootstrap::source_preparation::enrollment::phase;
mod source;

use super::{PreparedLegacyScope, Request};
use crate::storage::locks::{FileIdentity, FixedControlError};
use crate::storage::maintenance::legacy::bootstrap::source_preparation::confirmation::digest;
use {
    crate::storage::maintenance::legacy::guard::Observation,
    crate::storage::maintenance::legacy::guard::Record,
};

pub(super) fn prepare(
    prepared: &PreparedLegacyScope,
    observed: &Observation,
    root_use: FileIdentity,
    request: Option<&Request>,
) -> Result<Record, FixedControlError> {
    let mut after = observed.record;
    phase::prepare(&mut after, observed.commit.generation)?;
    if let Some(request) = request {
        after.operator_generation = request.generation;
        after.confirmation = digest(prepared);
    }
    source::update(prepared, root_use, &mut after)?;
    Ok(after)
}
