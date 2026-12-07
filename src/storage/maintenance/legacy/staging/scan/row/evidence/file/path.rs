mod format;

use super::super::super::super::super::{validation, KeyEncoding, Span};
use super::{Scanner, StagingIssue, StagingRowWitness};
use std::cmp::Ordering;

impl Scanner<'_> {
    pub(super) fn with_matching_path(
        &self,
        row: &StagingRowWitness,
        apply: impl FnOnce() -> Result<(), StagingIssue>,
    ) -> Result<(), StagingIssue> {
        #[cfg(windows)]
        const PATH_LIMIT: usize = 131072;
        #[cfg(not(windows))]
        const PATH_LIMIT: usize = 4096;
        let mut bytes = self.memory.reserve(PATH_LIMIT)?.bytes(PATH_LIMIT)?;
        let len = validation::copy_decoded_key(
            self.source,
            row.fields[3],
            KeyEncoding::JsonDecoded,
            bytes.as_mut_slice(),
            self.memory,
        )?;
        format::check(&bytes.as_slice()[..len])?;
        self.require_matching_path(row)?;
        apply()
    }
    fn require_matching_path(&self, row: &StagingRowWitness) -> Result<(), StagingIssue> {
        if row.fields[7] == Span::default()
            || validation::compare_decoded_spans(
                self.source,
                row.fields[3],
                self.source,
                row.fields[4],
                self.memory,
            )? != Ordering::Equal
        {
            return Err(StagingIssue::Unknown);
        }
        Ok(())
    }
}
