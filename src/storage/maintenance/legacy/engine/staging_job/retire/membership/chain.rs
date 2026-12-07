mod row;

use super::staging::StagingPayloadCertificate;

pub(super) struct Chain {
    pub(super) certificate: StagingPayloadCertificate,
    pub(super) digest: [u8; 32],
    pub(super) ordinal: u64,
}
