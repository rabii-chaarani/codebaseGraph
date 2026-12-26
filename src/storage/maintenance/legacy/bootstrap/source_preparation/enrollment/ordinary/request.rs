use crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource;

pub(super) struct Request {
    pub(super) mode: u8,
    pub(super) generation: u64,
    pub(super) source: Option<LegacyConfirmationSource>,
}
