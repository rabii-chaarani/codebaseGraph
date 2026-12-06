mod access;
mod direct;
mod managed;

use super::super::LegacyScope;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_guard::LegacyScopeKind;
use std::path::PathBuf;

pub(in crate::storage::maintenance_legacy_bootstrap) struct Location {
    pub(in crate::storage::maintenance_legacy_bootstrap) kind: LegacyScopeKind,
    pub(in crate::storage::maintenance_legacy_bootstrap) root: PathBuf,
    pub(in crate::storage::maintenance_legacy_bootstrap) artifact: PathBuf,
    pub(in crate::storage::maintenance_legacy_bootstrap) member: PathBuf,
    pub(in crate::storage::maintenance_legacy_bootstrap) database: PathBuf,
    pub(in crate::storage::maintenance_legacy_bootstrap) manifest: PathBuf,
    pub(in crate::storage::maintenance_legacy_bootstrap) writer: PathBuf,
    pub(in crate::storage::maintenance_legacy_bootstrap) key: [u8; 64],
    pub(in crate::storage::maintenance_legacy_bootstrap) member_name: [u8; 128],
    pub(in crate::storage::maintenance_legacy_bootstrap) member_len: usize,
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
