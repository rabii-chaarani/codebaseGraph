use crate::storage::maintenance::legacy::guard::LegacyScopeKind;
use {
    crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion,
    crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner,
};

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
