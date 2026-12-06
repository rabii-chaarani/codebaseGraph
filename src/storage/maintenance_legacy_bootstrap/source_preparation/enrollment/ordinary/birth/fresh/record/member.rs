use crate::storage::locks::{FileIdentity, FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_admission::LegacyConfirmationSource;
use crate::storage::maintenance_legacy_bootstrap::Entry;
use crate::storage::maintenance_legacy_guard::{invalid, LegacyScopeKind};

pub(super) fn identity(entries: &[Entry; 10]) -> Result<FileIdentity, FixedControlError> {
    Ok(entries[3]
        .stamp
        .ok_or_else(|| invalid(Problem::Changed))?
        .identity())
}

pub(super) fn confirmation_source(
    kind: LegacyScopeKind,
    source: Option<LegacyConfirmationSource>,
) -> Option<LegacyConfirmationSource> {
    match kind {
        LegacyScopeKind::ManagedAdministration | LegacyScopeKind::DefaultDirect => source,
        _ => None,
    }
}
