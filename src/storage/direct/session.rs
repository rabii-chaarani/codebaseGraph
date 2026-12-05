mod paths;
mod publish;

use super::{residue::cleanup_candidate_set, DirectStore};
use crate::error::NativeError;
use crate::storage::locks::WriterLease;

#[derive(Debug)]
pub(crate) struct DirectWriteSession {
    store: DirectStore,
    writer_lease: Option<WriterLease>,
    finished: bool,
    retirement_issue: Option<NativeError>,
}

impl DirectWriteSession {
    pub(crate) fn writer_lease(&self) -> Result<&WriterLease, NativeError> {
        // A completed publication keeps holding the writer until the session ends.
        self.writer_lease
            .as_ref()
            .ok_or_else(|| NativeError::InvalidInput("write session is finished".into()))
    }

    pub(super) fn new(store: DirectStore, writer_lease: WriterLease) -> Self {
        Self {
            store,
            writer_lease: Some(writer_lease),
            finished: false,
            retirement_issue: None,
        }
    }

    pub(crate) fn finish(mut self) {
        // Preserve any journaled candidates for a later recovery attempt.
        self.finished = true;
        drop(self.writer_lease.take());
    }
}

impl Drop for DirectWriteSession {
    fn drop(&mut self) {
        if self.finished {
            return;
        }
        // Clean unpublished files while still holding the actual writer lease.
        let _ = cleanup_candidate_set(&self.store.layout);
        drop(self.writer_lease.take());
    }
}
