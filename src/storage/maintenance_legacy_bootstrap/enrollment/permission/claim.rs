use crate::storage::maintenance_admission::LegacyConfirmationSource;

pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) struct Claim<'a> {
    pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) generation: u64,
    pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) source:
        Option<&'a LegacyConfirmationSource>,
}
