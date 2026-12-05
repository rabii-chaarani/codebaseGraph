#[derive(Clone, Copy)]
pub(in crate::storage::maintenance_legacy_stream) struct FrameLink {
    pub(in crate::storage::maintenance_legacy_stream) sequence: u64,
    pub(in crate::storage::maintenance_legacy_stream) context: [u8; 32],
    pub(in crate::storage::maintenance_legacy_stream) previous: [u8; 32],
    pub(in crate::storage::maintenance_legacy_stream) digest: [u8; 32],
    pub(in crate::storage::maintenance_legacy_stream) length: u64,
}
