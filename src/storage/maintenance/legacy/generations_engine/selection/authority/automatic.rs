use super::{FixedControlError, MemoryBox, Search};
use crate::storage::inventory::default_direct;
use crate::storage::layout::direct::bundle::artifact_root_for;
use std::path::Path;
use {
    crate::storage::maintenance::lifecycle::ownership::prepare_automatic_direct,
    crate::storage::maintenance::lifecycle::ownership::PreparedAutomaticDirect,
};

pub(super) fn prepare(
    search: &Search<'_>,
    artifact: &Path,
) -> Result<Option<MemoryBox<PreparedAutomaticDirect>>, FixedControlError> {
    let pair = default_direct(search.target);
    if artifact != artifact_root_for(&pair.database, &pair.manifest) {
        return Ok(None);
    }
    prepare_automatic_direct(&pair.database, &pair.manifest, search.memory)
}
