use super::super::super::super::super::StagingIssue;
use super::super::super::super::number::get64;
use super::super::super::super::spans;
use super::super::super::STAGING_CHECKPOINT_BYTES;
use super::Progress;
use crate::storage::maintenance::inspection::validation::Span;

impl Progress {
    pub(in crate::storage::maintenance::legacy::staging::wire::checkpoint::decode) fn decode(
        bytes: &[u8; STAGING_CHECKPOINT_BYTES],
        len: u64,
    ) -> Result<Self, StagingIssue> {
        let next = get64(&bytes[24..]);
        let rows = get64(&bytes[416..]);
        let previous = spans::decode(&bytes[456..504], len)?;
        if next > len || !valid_progress(bytes[8], next, rows, &previous, len) {
            return Err(StagingIssue::Unknown);
        }
        Ok(Self {
            next,
            rows,
            previous,
        })
    }
}

fn valid_progress(stage: u8, next: u64, rows: u64, previous: &[Span; 3], len: u64) -> bool {
    if rows == 0 {
        return next == 0 && stage == 0 && previous.iter().all(|span| *span == Span::default());
    }
    stage == 0 || next == len
}
