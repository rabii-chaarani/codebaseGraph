mod address;

use super::super::super::StagingIssue;
use super::super::number::get64;
use super::super::seal::checked;
use super::super::spans;
use super::{StagingRowWitness, STAGING_ROW_BYTES};
use address::Address;

impl StagingRowWitness {
    pub(crate) fn decode(bytes: &[u8; STAGING_ROW_BYTES]) -> Result<Self, StagingIssue> {
        if !valid_envelope(bytes) {
            return Err(StagingIssue::Unknown);
        }
        let Address {
            profile,
            name,
            name_len,
            parent,
            stamp,
        } = Address::decode(bytes)?;
        Ok(Self {
            profile,
            parent,
            name,
            name_len,
            stamp,
            ordinal: get64(&bytes[384..]),
            fields: spans::decode(&bytes[400..528], stamp.len())?,
        })
    }
}

fn valid_envelope(bytes: &[u8; STAGING_ROW_BYTES]) -> bool {
    &bytes[..8] == b"CGLGSR01"
        && checked(bytes)
        && [13..16, 24..32, 287..288, 392..400, 528..736]
            .into_iter()
            .all(|range| bytes[range].iter().all(|byte| *byte == 0))
}
