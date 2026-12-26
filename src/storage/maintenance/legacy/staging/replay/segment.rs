mod frame;
mod open;
mod row;

use super::StagingPayloadCertificate;
use std::fs::File;

pub(super) struct Segment {
    certificate: StagingPayloadCertificate,
    file: File,
    ordinal: u64,
    chain: [u8; 32],
}
