#[derive(Clone, Copy)]
pub(in crate::storage::maintenance::legacy::stream) struct FrameLink {
    pub(in crate::storage::maintenance::legacy::stream) sequence: u64,
    pub(in crate::storage::maintenance::legacy::stream) context: [u8; 32],
    pub(in crate::storage::maintenance::legacy::stream) previous: [u8; 32],
    pub(in crate::storage::maintenance::legacy::stream) digest: [u8; 32],
    pub(in crate::storage::maintenance::legacy::stream) length: u64,
}
