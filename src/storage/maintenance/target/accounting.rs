use std::path::Path;

use crate::storage::inventory::{DirectPair, MaintenanceTarget};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

use super::AccountedMaintenanceTarget;

impl AccountedMaintenanceTarget {
    pub(crate) fn copy_from(
        target: &MaintenanceTarget,
        memory: &CleanupMemory,
    ) -> Result<Self, ResourceLimit> {
        let pair = target.direct_pair.as_ref();
        let reservation = reserve_target_paths(
            memory,
            [
                Some(target.repository_root.as_path()),
                Some(target.state_root.as_path()),
                target.storage_root.as_deref(),
                target.config_path.as_deref(),
                pair.map(|pair| pair.database.as_path()),
                pair.map(|pair| pair.manifest.as_path()),
            ],
        )?;
        Ok(Self {
            target: target.clone(),
            _reservation: reservation,
            _arc_reservation: None,
        })
    }

    pub(crate) fn from_paths(
        repository: &Path,
        state: &Path,
        storage: Option<&Path>,
        direct: Option<(&Path, &Path)>,
        config: Option<&Path>,
        memory: &CleanupMemory,
    ) -> Result<Self, ResourceLimit> {
        let reservation = reserve_target_paths(
            memory,
            [
                Some(repository),
                Some(state),
                storage,
                config,
                direct.map(|pair| pair.0),
                direct.map(|pair| pair.1),
            ],
        )?;
        Ok(Self {
            target: MaintenanceTarget {
                repository_root: repository.to_path_buf(),
                state_root: state.to_path_buf(),
                storage_root: storage.map(Path::to_path_buf),
                direct_pair: direct.map(|(database, manifest)| DirectPair {
                    database: database.to_path_buf(),
                    manifest: manifest.to_path_buf(),
                }),
                config_path: config.map(Path::to_path_buf),
            },
            _reservation: reservation,
            _arc_reservation: None,
        })
    }
}

fn reserve_target_paths(
    memory: &CleanupMemory,
    paths: [Option<&Path>; 6],
) -> Result<MemoryReservation, ResourceLimit> {
    let mut bytes = std::mem::size_of::<MaintenanceTarget>();
    for path in paths.into_iter().flatten() {
        bytes = bytes
            .checked_add(path.as_os_str().len())
            .ok_or(ResourceLimit::ArithmeticOverflow)?;
    }
    memory.reserve(bytes)
}
