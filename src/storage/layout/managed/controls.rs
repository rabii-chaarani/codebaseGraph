use super::ManagedLayout;
use std::path::PathBuf;

// Stable names for the independent lock and coordination roles.
impl ManagedLayout {
    pub(crate) fn writer_lock_path(&self) -> PathBuf {
        self.storage_root.join("writer.lock")
    }

    pub(crate) fn state_lock_path(&self) -> PathBuf {
        self.storage_root.join("state.lock")
    }

    pub(crate) fn refresh_lock_path(&self) -> PathBuf {
        self.storage_root.join("refresh.lock")
    }

    pub(crate) fn worker_lock_path(&self) -> PathBuf {
        self.storage_root.join("worker.lock")
    }

    pub(crate) fn worker_state_path(&self) -> PathBuf {
        self.storage_root.join("worker.json")
    }

    pub(crate) fn coordinator_lock_path(&self) -> PathBuf {
        self.storage_root.join("coordinator.lock")
    }

    pub(crate) fn coordinator_state_path(&self) -> PathBuf {
        self.storage_root.join("coordinator.json")
    }
}
