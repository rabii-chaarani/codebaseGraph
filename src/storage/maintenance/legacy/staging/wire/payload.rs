mod access;
mod decode;
mod encode;

use super::row::StagingRowWitness;

pub(crate) const STAGING_PAYLOAD_BYTES: usize = 768;

#[derive(Clone, Copy)]
pub(crate) struct StagingPayloadCertificate {
    pub(in crate::storage::maintenance::legacy::staging) row: StagingRowWitness,
    pub(crate) digest: [u8; 32],
    pub(crate) rows: u64,
    pub(crate) witness_chain: [u8; 32],
    pub(crate) source_context: [u8; 32],
}
