//! Read-only, advisory observations. An inventory never grants deletion authority.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

mod direct_geometry;
pub(crate) mod measurement;
mod metadata;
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
