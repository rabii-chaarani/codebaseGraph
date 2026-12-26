use super::{window, ManifestCursor, Span};
use crate::storage::maintenance::legacy::association::{CleanupMemory, LegacyIssue};
use std::fs::File;

impl ManifestCursor {
    pub(in crate::storage::maintenance::legacy::association) fn new(
        file: &File,
        range: Span,
        memory: &CleanupMemory,
    ) -> Result<Self, LegacyIssue> {
        let _reader = window::object(file, range.start, range.end, false, memory)?;
        Ok(Self::at(range.end, range.start + 1, None))
    }

    pub(in crate::storage::maintenance::legacy::association) fn resume(
        file: &File,
        range: Span,
        next_offset: u64,
        previous: Option<Span>,
        memory: &CleanupMemory,
    ) -> Result<Self, LegacyIssue> {
        if next_offset <= range.start || next_offset >= range.end {
            return Err(LegacyIssue::Unknown);
        }
        let _reader = window::object(file, next_offset, range.end, true, memory)?;
        Ok(Self::at(range.end, next_offset, previous))
    }

    fn at(end: u64, next_offset: u64, previous: Option<Span>) -> Self {
        Self {
            end,
            previous,
            next_offset,
            done: false,
        }
    }
}
