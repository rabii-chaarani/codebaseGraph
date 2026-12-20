use super::super::{
    LegacyClosedVersion, LegacySourceOwner, PreparedLegacyScope, PreparedLegacyStagingScope,
};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;

pub(crate) fn reopen_legacy_source_owner(
    prepared: &mut PreparedLegacyScope,
    expected: &LegacyClosedVersion,
    memory: &CleanupMemory,
) -> Result<LegacySourceOwner, FixedControlError> {
    super::reopen::owner(
        &mut prepared.binding,
        &prepared.location.root,
        &prepared.paths.controls,
        expected,
        false,
        memory,
    )
}

pub(crate) fn reopen_legacy_staging_owner(
    prepared: &mut PreparedLegacyStagingScope,
    expected: &LegacyClosedVersion,
    memory: &CleanupMemory,
) -> Result<LegacySourceOwner, FixedControlError> {
    super::reopen::owner(
        &mut prepared.binding,
        &prepared.root,
        &prepared.paths,
        expected,
        true,
        memory,
    )
}
