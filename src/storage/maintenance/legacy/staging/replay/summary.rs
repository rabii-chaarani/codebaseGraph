#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::storage::maintenance::legacy::staging) struct ReplaySummary {
    pub(in crate::storage::maintenance::legacy::staging) payloads: u64,
    pub(in crate::storage::maintenance::legacy::staging) rows: u64,
    pub(in crate::storage::maintenance::legacy::staging) digest: [u8; 32],
}
