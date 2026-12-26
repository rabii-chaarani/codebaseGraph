mod budget;
mod open;

use super::super::super::{Source, Span};
use super::{CleanupMemory, StagingIssue, StagingRowWitness};
use crate::storage::maintenance::collection::budget::MemoryReservation;
use std::fs::File;

pub(super) struct Draft {
    pub(super) row: StagingRowWitness,
    file: File,
    _floor: MemoryReservation,
}

impl Draft {
    pub(super) fn source(&self) -> Source<'_> {
        Source {
            file: &self.file,
            len: self.row.stamp.len(),
        }
    }
}
