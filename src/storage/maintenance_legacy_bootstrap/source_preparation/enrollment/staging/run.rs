use super::{birth, publication, Request};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_bootstrap::{
    PreparedLegacyStagingScope, PreparedSourceObservation,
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
