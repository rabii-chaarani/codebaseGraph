use super::closed_version::{phase::is_closed, LegacyClosedVersion};
use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::CleanupMemory,
        legacy::{
            bootstrap::{
                source_observation::accepted_source_observation, PreparedLegacyStagingScope,
            },
            guard::LegacyScopeKind,
        },
    },
};

pub(crate) fn observe_legacy_staging_source_version(
    prepared: &mut PreparedLegacyStagingScope,
    memory: &CleanupMemory,
) -> Result<Option<LegacyClosedVersion>, FixedControlError> {
    if !prepared.binding.is_current()? {
        return Ok(None);
    }
    let Some(accepted) = accepted_source_observation(&prepared.root, &prepared.paths, memory)?
    else {
        return Ok(None);
    };
    let (binding, record) = &*accepted;
    if binding.kind != LegacyScopeKind::NativeStaging
        || binding.root != prepared.root_stamp.identity()
        || record.member != prepared.staging_stamp.identity()
        || !is_closed(record.phase)
    {
        return Ok(None);
    }
    Ok(Some(LegacyClosedVersion::from_records(binding, record)))
}
