use crate::storage::maintenance_legacy_bootstrap::PreparedLegacyScope;
use crate::storage::maintenance_legacy_guard::LegacyScopeKind;

pub(in crate::storage::maintenance_legacy_bootstrap) fn digest(
    prepared: &PreparedLegacyScope,
) -> [u8; 32] {
    if prepared.location.kind == LegacyScopeKind::ManagedAdministration {
        return prepared.captured.controls.cohort_scope;
    }
    prepared.binding.digest()
}
