#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(in crate::storage::maintenance::legacy::stream) struct StreamPosition {
    pub(in crate::storage::maintenance::legacy::stream) offset: u64,
    pub(in crate::storage::maintenance::legacy::stream) sequence: u64,
    pub(in crate::storage::maintenance::legacy::stream) digest: [u8; 32],
}
