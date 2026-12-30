//! Transactional storage for an explicitly configured database and manifest.
mod admission;
mod bundle;
mod filesystem;
mod journal;
mod publication;
mod read;
mod recovery;
mod residue;
#[cfg(test)]
mod session;

#[cfg(test)]
pub(crate) use journal::{DirectPublishJournal, DirectPublishPhase};
#[cfg(test)]
pub(crate) use session::DirectWriteSession;

use crate::error::NativeError;
use crate::storage::layout::direct::DirectLayout;
use crate::storage::locks::{open_locked, LockMode, WriterLease};

#[cfg(test)]
#[path = "direct/tests/faults.rs"]
pub(crate) mod faults;

#[derive(Debug, Clone)]
pub(crate) struct DirectStore {
    layout: DirectLayout,
}

impl DirectStore {
    pub(crate) fn new(layout: DirectLayout) -> Result<Self, NativeError> {
        layout.validate()?;
        Ok(Self { layout })
    }

    fn open_writer_lock(&self) -> Result<WriterLease, NativeError> {
        // Readers also hold this lock exclusively until recovery is ruled out.
        open_locked(self.layout.writer_lock_path(), LockMode::Exclusive)
    }
}
