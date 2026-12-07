use super::super::row::StagingRowWitness;
use super::super::seal::hash;
use super::{StagingPayloadCertificate, STAGING_PAYLOAD_BYTES};

impl StagingPayloadCertificate {
    pub(crate) fn witness_address(&self) -> &StagingRowWitness {
        &self.row
    }
    pub(crate) fn certificate_digest(&self) -> [u8; 32] {
        let mut bytes = [0; STAGING_PAYLOAD_BYTES];
        self.encode(&mut bytes);
        hash(&bytes)
    }
}
