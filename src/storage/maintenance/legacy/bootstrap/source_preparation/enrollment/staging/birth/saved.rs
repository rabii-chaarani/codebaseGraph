use super::PreparedLegacyStagingScope;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyScopeKind,
    crate::storage::maintenance::legacy::guard::SourceCreationCapsule,
};

pub(super) fn verify(
    prepared: &mut PreparedLegacyStagingScope,
    saved: SourceCreationCapsule,
) -> Result<SourceCreationCapsule, FixedControlError> {
    if saved.template.kind != LegacyScopeKind::NativeStaging
        || saved.template.repository != prepared.repository
        || saved.permission.member != prepared.staging_stamp.identity()
        || saved.permission.database.is_some()
        || saved.permission.manifest.is_some()
    {
        return Err(invalid(Problem::Changed));
    }
    prepared.job = saved.permission.job;
    Ok(saved)
}
