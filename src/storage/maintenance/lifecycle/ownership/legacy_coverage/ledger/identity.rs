use super::FileIdentity;

#[derive(Clone, Copy)]
pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) struct LedgerBinding {
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) managed:
        FileIdentity,
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) artifact:
        FileIdentity,
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) writer: FileIdentity,
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) coordination:
        FileIdentity,
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) nonce: [u8; 32],
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) scope: [u8; 32],
}
