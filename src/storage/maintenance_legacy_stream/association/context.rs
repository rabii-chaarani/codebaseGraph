mod canonical;

use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance_backup::BackupAddress;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_bootstrap::LegacySourceOwner;
use crate::storage::maintenance_ownership::{ReferenceDomain, ReferenceEpoch};
use std::path::Path;

pub(crate) struct AssociationRequest<'a> {
    pub(crate) target: &'a MaintenanceTarget,
    pub(crate) domain: &'a ReferenceDomain,
    pub(crate) expected: &'a ReferenceEpoch,
    pub(crate) artifact_root_path: &'a Path,
    pub(crate) repository_root: &'a Path,
    pub(crate) owner: Option<&'a LegacySourceOwner>,
    pub(crate) backup: Option<BackupAddress>,
    pub(crate) memory: &'a CleanupMemory,
    pub(crate) cancel: &'a dyn Fn() -> bool,
}
