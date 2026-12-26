mod address;
mod progress;

use super::super::super::StagingIssue;
use super::super::seal::checked;
use super::{StagingProjectionCheckpoint, STAGING_CHECKPOINT_BYTES};
use progress::Progress;

impl StagingProjectionCheckpoint {
    pub(crate) fn decode(bytes: &[u8; STAGING_CHECKPOINT_BYTES]) -> Result<Self, StagingIssue> {
        if !valid_envelope(bytes) {
            return Err(StagingIssue::Unknown);
        }
        let row = address::decode(bytes)?;
        let Progress {
            next,
            rows,
            previous,
        } = Progress::decode(bytes, row.stamp.len())?;
        Ok(Self {
            row,
            source_context: bytes[384..416].try_into().unwrap(),
            next,
            rows,
            chain: bytes[424..456].try_into().unwrap(),
            previous,
            stage: bytes[8],
        })
    }
}

fn valid_envelope(bytes: &[u8; STAGING_CHECKPOINT_BYTES]) -> bool {
    &bytes[..8] == b"CGSTGP01"
        && checked(bytes)
        && bytes[8] <= 2
        && [14..16, 287..288, 504..736]
            .into_iter()
            .all(|range| bytes[range].iter().all(|byte| *byte == 0))
}
