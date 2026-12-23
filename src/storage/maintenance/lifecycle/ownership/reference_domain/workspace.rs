use std::path::PathBuf;

use crate::storage::layout::direct::controls::DirectWorkerPaths;

use super::ReferenceDomain;

mod registry;
mod retirement;

pub(in crate::storage::maintenance::lifecycle::ownership) fn reference_worker_path(
    domain: &ReferenceDomain,
) -> PathBuf {
    match &domain.raw_address {
        Some(pair) => DirectWorkerPaths::new(&pair[0], &pair[1]).lock_path(),
        None => domain.destination_root.join("worker.lock"),
    }
}

impl ReferenceDomain {
    pub(crate) fn workspace_startup_path(&self) -> PathBuf {
        self.destination_root.join(".workspace-startup.lock")
    }
}

impl ReferenceDomain {
    fn direct_registry(&self, kind: u8) -> Option<PathBuf> {
        self.raw_address.as_ref().map(|pair| {
            let paths = DirectWorkerPaths::new(&pair[0], &pair[1]);
            if kind == 2 {
                paths.worker_root()
            } else {
                paths.phase_root()
            }
        })
    }
}
