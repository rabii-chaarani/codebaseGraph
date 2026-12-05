#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(in crate::storage::maintenance_legacy_stream) struct StreamPosition {
    pub(in crate::storage::maintenance_legacy_stream) offset: u64,
    pub(in crate::storage::maintenance_legacy_stream) sequence: u64,
    pub(in crate::storage::maintenance_legacy_stream) digest: [u8; 32],
}
