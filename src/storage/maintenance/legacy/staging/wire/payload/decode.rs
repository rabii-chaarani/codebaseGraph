use super::super::super::StagingIssue;
use super::super::number::get64;
use super::super::row::StagingRowWitness;
use super::super::seal::{checked, finish};
use super::{StagingPayloadCertificate, STAGING_PAYLOAD_BYTES};

impl StagingPayloadCertificate {
    pub(crate) fn decode(bytes: &[u8; STAGING_PAYLOAD_BYTES]) -> Result<Self, StagingIssue> {
        if &bytes[..8] != b"CGLGSP01" || !checked(bytes) || bytes[504..736].iter().any(|b| *b != 0)
        {
            return Err(StagingIssue::Unknown);
        }
        let mut row = *bytes;
        row[..8].copy_from_slice(b"CGLGSR01");
        row[400..528].fill(0);
        finish(&mut row);
        let row = StagingRowWitness::decode(&row)?;
        if row.ordinal != 0 {
            return Err(StagingIssue::Unknown);
        }
        Ok(Self {
            row,
            digest: bytes[400..432].try_into().unwrap(),
            rows: get64(&bytes[432..]),
            witness_chain: bytes[440..472].try_into().unwrap(),
            source_context: bytes[472..504].try_into().unwrap(),
        })
    }
}
