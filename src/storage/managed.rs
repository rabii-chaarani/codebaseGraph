mod generation;
mod publication;
mod read;
mod recovery;
mod reports;
mod write;

#[cfg(test)]
#[path = "managed/tests/cleanup.rs"]
mod cleanup;
#[cfg(test)]
#[path = "managed/tests/faults.rs"]
mod faults;
#[cfg(test)]
#[path = "managed/tests/mod.rs"]
mod transaction_janitor_tests;

#[cfg(test)]
pub(crate) use faults::{
    inject_managed_fault, inject_scoped_managed_sync_fault, set_managed_cleanup_hook, ManagedFault,
};
pub(crate) use generation::{ActiveGeneration, GenerationMetadata, GenerationRetirement};
pub(crate) use read::ManagedReadSnapshot;
pub(crate) use reports::ManagedJanitorReport;
pub(crate) use write::ManagedWriteSession;

use crate::error::NativeError;
use crate::storage::layout::managed::ManagedLayout;
use crate::storage::locks::{open_locked, LockMode, StateLease, WriterLease};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub(crate) enum StorageMode {
    Direct,
    LegacyManagedV1,
    ManagedV2,
}

#[derive(Debug, Clone)]
pub(crate) struct ManagedStore {
    layout: ManagedLayout,
}

impl ManagedStore {
    pub(crate) fn new(layout: ManagedLayout) -> Self {
        Self { layout }
    }

    pub(crate) fn layout(&self) -> &ManagedLayout {
        &self.layout
    }

    pub(crate) fn ensure_layout(&self) -> Result<(), NativeError> {
        self.layout.ensure_roots()
    }

    fn open_state_lock(&self, mode: LockMode) -> Result<StateLease, NativeError> {
        // The state lease covers pointer resolution through acquisition of the
        // generation lease. It is separate from the long-lived writer lease.
        open_locked(self.layout.state_lock_path(), mode)
    }

    fn open_writer_lock(&self) -> Result<WriterLease, NativeError> {
        open_locked(self.layout.writer_lock_path(), LockMode::Exclusive)
    }

    fn read_active_with_shared_lock(&self) -> Result<Option<ActiveGeneration>, NativeError> {
        let _lease = self.open_state_lock(LockMode::Shared)?;
        self.read_active_generation()
    }
}

pub(crate) struct GraphStorage;

impl GraphStorage {
    pub(crate) fn managed(storage_root: impl Into<PathBuf>) -> ManagedStore {
        ManagedStore::new(ManagedLayout::new(storage_root))
    }
}
