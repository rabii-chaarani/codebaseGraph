mod access;
mod direct;
mod managed;

use super::super::LegacyScope;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::guard::LegacyScopeKind;
use std::path::PathBuf;

pub(in crate::storage::maintenance::legacy::bootstrap) struct Location {
    pub(in crate::storage::maintenance::legacy::bootstrap) kind: LegacyScopeKind,
    pub(in crate::storage::maintenance::legacy::bootstrap) root: PathBuf,
    pub(in crate::storage::maintenance::legacy::bootstrap) artifact: PathBuf,
    pub(in crate::storage::maintenance::legacy::bootstrap) member: PathBuf,
    pub(in crate::storage::maintenance::legacy::bootstrap) database: PathBuf,
    pub(in crate::storage::maintenance::legacy::bootstrap) manifest: PathBuf,
    pub(in crate::storage::maintenance::legacy::bootstrap) writer: PathBuf,
    pub(in crate::storage::maintenance::legacy::bootstrap) key: [u8; 64],
    pub(in crate::storage::maintenance::legacy::bootstrap) member_name: [u8; 128],
    pub(in crate::storage::maintenance::legacy::bootstrap) member_len: usize,
}

pub(super) fn describe(
    target: &MaintenanceTarget,
    scope: LegacyScope<'_>,
    memory: &CleanupMemory,
) -> Result<Location, FixedControlError> {
    use LegacyScopeKind::{ManagedAdministration, ManagedGeneration};
    let (root, member, kind) = match scope {
        LegacyScope::DefaultDirect {
            pair,
            artifact_root,
        } => return direct::describe(target, pair, artifact_root),
        LegacyScope::ManagedGeneration {
            storage_root,
            generation_root,
        } => (storage_root, generation_root, ManagedGeneration),
        LegacyScope::ManagedAdministration {
            storage_root,
            generation_root,
        } => (storage_root, generation_root, ManagedAdministration),
    };
    managed::describe(target, root, member, kind, memory)
}
