mod content;
mod path;

use super::{Scanner, StagingIssue, StagingRowWitness};

impl Scanner<'_> {
    pub(super) fn verify_file(&self, row: &StagingRowWitness) -> Result<(), StagingIssue> {
        self.with_matching_path(row, || self.verify_content(row))
    }
}
