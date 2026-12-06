mod payload;

use super::PreparedLegacyScope;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyScopeKind,
    crate::storage::maintenance::legacy::guard::SourceCreationCapsule,
};

pub(super) fn verify(
    prepared: &mut PreparedLegacyScope,
    saved: SourceCreationCapsule,
) -> Result<SourceCreationCapsule, FixedControlError> {
    prepared.captured.job = saved.permission.job;
    let location = &prepared.location;
    let entries = &prepared.captured.entries;
    if saved.template.kind != location.kind
        || saved.template.key != location.key
        || saved.template.repository != entries[1].stamp.unwrap().identity()
        || saved.permission.cache != entries[2].stamp.unwrap().identity()
    {
        return Err(invalid(Problem::Changed));
    }
    if location.kind != LegacyScopeKind::ManagedAdministration {
        payload::verify(entries, &saved.permission)?;
    }
    Ok(saved)
}
