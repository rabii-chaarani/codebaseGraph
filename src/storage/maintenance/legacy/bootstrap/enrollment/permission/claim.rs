use crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource;

pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) struct Claim<'a> {
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) generation: u64,
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) source:
        Option<&'a LegacyConfirmationSource>,
}
