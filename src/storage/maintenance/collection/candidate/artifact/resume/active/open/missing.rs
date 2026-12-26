use super::super::super::super::super::{absent, io};
use super::{CandidateError, Resume, Work};

impl Resume<'_> {
    pub(super) fn finished_without_directory(self) -> Result<Option<Work>, CandidateError> {
        match self.slot.root.open_readonly_file(&self.leaf.tombstone()) {
            Err(error) if absent(&error) => self.complete_leaf().map(Some),
            Err(error) => Err(io(error)),
            Ok(_) => Err(CandidateError::Stale),
        }
    }
}
