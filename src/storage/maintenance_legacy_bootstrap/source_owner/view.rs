use crate::storage::maintenance_legacy_bootstrap::{LegacyClosedVersion, LegacySourceOwner};
use crate::storage::maintenance_legacy_guard::LegacyScopeKind;

/// A closed operational source version, not program origin or deletion proof.
impl LegacySourceOwner {
    pub(crate) fn closed_version(&self) -> LegacyClosedVersion {
        LegacyClosedVersion::from_records(&self.binding, &self.record)
    }
}

impl LegacySourceOwner {
    pub(crate) fn is_administrative(&self) -> bool {
        self.binding.kind == LegacyScopeKind::ManagedAdministration
    }
}
