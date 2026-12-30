//! Read-only, advisory observations. An inventory never grants deletion authority.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

mod direct_geometry;
pub(crate) mod measurement;
mod metadata;
#[cfg(unix)]
#[cfg(test)]
pub(super) use metadata::allocation;
mod paths;
mod physical;
mod roles;

pub(crate) use paths::{real_path, same_physical_path};
pub(crate) use roles::{bound_roles_overlap_paths, default_direct};

#[cfg(test)]
#[path = "inventory/tests/detailed.rs"]
mod detailed;
#[cfg(test)]
pub(crate) use detailed::{bound_roles_overlap, observe_binding, ObservedBinding};
#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct MaintenanceTarget {
    pub repository_root: PathBuf,
    pub state_root: PathBuf,
    pub storage_root: Option<PathBuf>,
    pub direct_pair: Option<DirectPair>,
    #[serde(default)]
    pub config_path: Option<PathBuf>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct DirectPair {
    pub database: PathBuf,
    pub manifest: PathBuf,
}

/// Paths copied by the measurement and backup walkers. Configuration is read separately.
pub(crate) fn data_path_bytes(target: &MaintenanceTarget) -> Option<usize> {
    let pair = target.direct_pair.as_ref();
    [
        Some(&target.repository_root),
        Some(&target.state_root),
        target.storage_root.as_ref(),
        pair.map(|p| &p.database),
        pair.map(|p| &p.manifest),
    ]
    .into_iter()
    .flatten()
    .try_fold(0usize, |sum, path| sum.checked_add(path.as_os_str().len()))
}

#[test]
fn data_path_budget_counts_selected_roots_and_both_direct_paths() {
    let mut target = MaintenanceTarget {
        repository_root: "aaa".into(),
        state_root: "bb".into(),
        storage_root: None,
        direct_pair: None,
        config_path: Some("config.json".into()),
    };
    assert_eq!(data_path_bytes(&target), Some(5));
    target.storage_root = Some("cccc".into());
    target.direct_pair = Some(DirectPair {
        database: "d".into(),
        manifest: "ee".into(),
    });
    assert_eq!(data_path_bytes(&target), Some(12));
}

pub(crate) fn target_paths(target: &MaintenanceTarget) -> [Option<&std::path::Path>; 6] {
    [
        Some(target.repository_root.as_path()),
        Some(target.state_root.as_path()),
        target.storage_root.as_deref(),
        target.config_path.as_deref(),
        target
            .direct_pair
            .as_ref()
            .map(|pair| pair.database.as_path()),
        target
            .direct_pair
            .as_ref()
            .map(|pair| pair.manifest.as_path()),
    ]
}
