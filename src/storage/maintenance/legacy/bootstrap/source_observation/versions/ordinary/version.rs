use super::super::closed_version::{phase::is_closed, LegacyClosedVersion};
use super::read::accepted;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;

pub(crate) fn observe_legacy_source_version(
    prepared: &mut PreparedLegacyScope,
    memory: &CleanupMemory,
) -> Result<Option<LegacyClosedVersion>, FixedControlError> {
    let Some(accepted) = accepted(prepared, memory)? else {
        return Ok(None);
    };
    let (binding, record) = &*accepted;
    if binding.kind != prepared.location.kind
        || binding.root != prepared.captured.entries[0].stamp.unwrap().identity()
        || binding.key != prepared.location.key
        || !is_closed(record.phase)
    {
        return Ok(None);
    }
    Ok(Some(LegacyClosedVersion::from_records(binding, record)))
}
