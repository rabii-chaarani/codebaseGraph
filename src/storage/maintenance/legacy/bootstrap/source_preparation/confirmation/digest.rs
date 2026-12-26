use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;
use crate::storage::maintenance::legacy::guard::LegacyScopeKind;

pub(in crate::storage::maintenance::legacy::bootstrap) fn digest(
    prepared: &PreparedLegacyScope,
) -> [u8; 32] {
    if prepared.location.kind == LegacyScopeKind::ManagedAdministration {
        return prepared.captured.controls.cohort_scope;
    }
    prepared.binding.digest()
}
