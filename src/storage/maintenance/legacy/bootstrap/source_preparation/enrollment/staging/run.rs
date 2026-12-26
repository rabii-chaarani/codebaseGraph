use super::{birth, publication, Request};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use {
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyStagingScope,
    crate::storage::maintenance::legacy::bootstrap::PreparedSourceObservation,
};

pub(super) fn prepare(
    prepared: &mut PreparedLegacyStagingScope,
    request: Option<Request>,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    prepared.observation =
        PreparedSourceObservation::read(&prepared.root, &prepared.paths, None, memory)?;
    if prepared.observation.is_some() {
        return publication::prepare(prepared, request, memory);
    }
    birth::prepare(prepared, request, memory)
}
