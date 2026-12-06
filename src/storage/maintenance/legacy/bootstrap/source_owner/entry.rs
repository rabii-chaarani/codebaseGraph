use super::super::{
    LegacyClosedVersion, LegacySourceOwner, PreparedLegacyScope, PreparedLegacyStagingScope,
};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::guard::invalid;

pub(crate) fn reopen_legacy_source_owner(
    prepared: &mut PreparedLegacyScope,
    expected: &LegacyClosedVersion,
    memory: &CleanupMemory,
) -> Result<LegacySourceOwner, FixedControlError> {
    if !prepared.binding.is_current()? {
        return Err(invalid(Problem::Changed));
    }
    super::reopen::owner(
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
    if !prepared.binding.is_current()? {
        return Err(invalid(Problem::Changed));
    }
    super::reopen::owner(&prepared.root, &prepared.paths, expected, true, memory)
}
