mod edge;
mod file;
mod id;

use super::super::super::{StagingIssue, StagingPayloadKind, StagingRowWitness};
use super::super::Scanner;

impl Scanner<'_> {
    pub(super) fn verify_row(&self, row: &StagingRowWitness) -> Result<(), StagingIssue> {
        self.validate_id(row)?;
        if row.profile.kind != StagingPayloadKind::Node {
            return self.verify_edge(row);
        }
        if row.profile.table == 15 {
            self.verify_file(row)?;
        }
        Ok(())
    }
}
