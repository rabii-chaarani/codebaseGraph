mod format;

use super::super::super::super::{validation, KeyEncoding};
use super::{Scanner, StagingIssue, StagingRowWitness};

impl Scanner<'_> {
    pub(super) fn validate_id(&self, row: &StagingRowWitness) -> Result<(), StagingIssue> {
        let sha = validation::key_sha1_prefix20(
            self.source,
            row.fields[4],
            KeyEncoding::JsonDecoded,
            self.memory,
        )?;
        let mut expected = [0; 64];
        let len = format::expected(row, &sha, &mut expected)?;
        if !self.literal(row.fields[0], &expected[..len])? {
            return Err(StagingIssue::Unknown);
        }
        Ok(())
    }
}
