mod compare;

use super::super::super::super::{recheck, CleanupMemory, RootedDirectory, Source};
use super::super::super::StagingIssue;
use super::{Chunks, StagingRowWitness};
use std::cmp::Ordering;

impl Chunks {
    pub(in crate::storage::maintenance::legacy::staging::replay) fn order(
        &self,
        root: &RootedDirectory,
        row: &StagingRowWitness,
        right: &Source<'_>,
        memory: &CleanupMemory,
    ) -> Result<(), StagingIssue> {
        let Some(prior) = self.last_row.filter(|_| row.ordinal == 0) else {
            return Ok(());
        };
        let left = root.open_readonly_file(&prior.name[..usize::from(prior.name_len)])?;
        recheck(prior.stamp, &left)?;
        let left = Source {
            file: &left,
            len: prior.stamp.len(),
        };
        if compare::rows(&left, &prior, right, row, memory)? != Ordering::Less {
            return Err(StagingIssue::Unknown);
        }
        Ok(())
    }
}
