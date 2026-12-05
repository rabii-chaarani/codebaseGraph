use super::DirectLayout;
use std::path::PathBuf;

mod workspace;
mod writer;

pub(crate) use workspace::DirectWorkerPaths;
pub(in crate::storage) use writer::writer_lock_path;

// All coordination paths share the same fingerprint but identify distinct roles.
impl DirectLayout {
    pub(crate) fn writer_lock_path(&self) -> PathBuf {
        writer_lock_path(self.db_path(), self.manifest_path())
    }

    pub(crate) fn refresh_lock_path(&self) -> PathBuf {
        self.destination_lock_path("refresh")
    }

    pub(crate) fn worker_lock_path(&self) -> PathBuf {
        DirectWorkerPaths::new(self.db_path(), self.manifest_path()).lock_path()
    }

    pub(crate) fn worker_workspace_root_path(&self) -> PathBuf {
        DirectWorkerPaths::new(self.db_path(), self.manifest_path()).worker_root()
    }

    pub(crate) fn phase_workspace_root(&self) -> PathBuf {
        self.worker_workspace_root_path().join("phases")
    }

    pub(crate) fn worker_state_path(&self) -> PathBuf {
        self.db_parent()
            .join(format!(".direct-worker-{}.json", self.destination_key()))
    }

    pub(crate) fn coordinator_lock_path(&self) -> PathBuf {
        self.destination_lock_path("coordinator")
    }

    pub(crate) fn coordinator_state_path(&self) -> PathBuf {
        self.db_parent().join(format!(
            ".direct-coordinator-{}.json",
            self.destination_key()
        ))
    }

    fn destination_lock_path(&self, role: &str) -> PathBuf {
        self.db_parent()
            .join(format!(".direct-{role}-{}.lock", self.destination_key()))
    }
}
