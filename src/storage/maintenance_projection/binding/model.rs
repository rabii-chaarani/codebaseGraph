use crate::storage::{
    inventory::DirectPair,
    locks::{FileIdentity, FixedFileStamp},
    maintenance_budget::MemoryReservation,
};
use std::path::PathBuf;

/// Fully resolved advisory selectors, never authority. Every owned native path
/// is covered by this shared-account envelope before any path allocation.
pub(crate) struct BoundConfiguration {
    pub(crate) storage: PathBuf,
    pub(crate) direct: Option<DirectPair>,
    pub(crate) config_path: PathBuf,
    pub(crate) config_stamp: Option<FixedFileStamp>,
    pub(crate) repository: FileIdentity,
    pub(crate) state: FileIdentity,
    pub(super) _paths: MemoryReservation,
    pub(super) _projected_paths: Option<MemoryReservation>,
}
