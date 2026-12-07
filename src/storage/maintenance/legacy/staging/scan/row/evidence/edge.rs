mod canonical;

use super::super::super::super::table_name;
use super::{Scanner, StagingIssue, StagingRowWitness};

impl Scanner<'_> {
    pub(super) fn verify_edge(&self, row: &StagingRowWitness) -> Result<(), StagingIssue> {
        let mut from = [0; 64];
        let mut to = [0; 64];
        let mut kind = [0; 256];
        let from_len = self.key(row.fields[5], &mut from)?;
        let to_len = self.key(row.fields[6], &mut to)?;
        let kind_len = self.key(row.fields[2], &mut kind)?;
        let table = table_name(row.profile.table)
            .ok_or(StagingIssue::Unknown)?
            .as_bytes();
        let mut bytes = [0; 512];
        let length = canonical::join(
            &mut bytes,
            [table, &from[..from_len], &to[..to_len], &kind[..kind_len]],
        );
        if !self.literal(row.fields[4], &bytes[..length])? {
            return Err(StagingIssue::Unknown);
        }
        Ok(())
    }
}
