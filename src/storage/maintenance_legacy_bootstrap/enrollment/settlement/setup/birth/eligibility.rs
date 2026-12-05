use super::{Permission, PreparedLegacyScope};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_legacy_bootstrap::PreparedSourceBirth;
use crate::storage::maintenance_legacy_guard::{invalid, LegacyScopeKind};

pub(super) fn authorize<'a>(
    prepared: &'a mut PreparedLegacyScope,
    permission: &Permission<'_>,
) -> Result<&'a mut PreparedSourceBirth, FixedControlError> {
    if prepared.location.kind == LegacyScopeKind::DefaultDirect
        && permission.confirmation.is_some()
        && prepared
            .confirmation_source
            .as_ref()
            .is_none_or(|source| source.version.is_some())
    {
        return Err(invalid(Problem::Changed));
    }
    let entries = &prepared.captured.entries;
    if entries[4].stamp.is_none() || entries[5].stamp.is_none() || !permission.permits_creation() {
        return Err(invalid(Problem::InvalidRecord));
    }
    prepared
        .birth
        .as_deref_mut()
        .ok_or_else(|| invalid(Problem::InvalidRecord))
}
