use super::{record, window, ManifestCursor};
use crate::storage::maintenance::legacy::association::{
    CleanupMemory, FileSource, LegacyIssue, ManifestRecord, Scanner,
};
use std::fs::File;

impl ManifestCursor {
    pub(in crate::storage::maintenance::legacy::association) fn next(
        &mut self,
        file: &File,
        memory: &CleanupMemory,
        cancel: &dyn Fn() -> bool,
    ) -> Result<Option<ManifestRecord>, LegacyIssue> {
        if self.done {
            return Ok(None);
        }
        let source = FileSource {
            file,
            len: file.metadata()?.len(),
        };
        let reader = window::object(file, self.next_offset, self.end, true, memory)?;
        let mut scanner = Scanner {
            source: &source,
            reader,
            memory,
            cancel,
            base: self.next_offset - 1,
        };
        record::advance(self, &mut scanner)
    }
}
