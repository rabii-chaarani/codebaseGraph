use std::path::Path;

use crate::error::NativeError;
use crate::storage::layout::{direct::DirectLayout, managed::ManagedLayout};

use super::{birth, invalid, reference_domain, registration, ArtifactUseLease, ReferenceDomain};

impl ReferenceDomain {
    pub(crate) fn for_managed_root(root: &Path) -> Result<Self, NativeError> {
        Self::managed(&ManagedLayout::new(root))
    }

    pub(crate) fn for_direct_paths(database: &Path, manifest: &Path) -> Result<Self, NativeError> {
        Self::direct(&DirectLayout::new(database, manifest))
    }

    pub(crate) fn managed(layout: &ManagedLayout) -> Result<Self, NativeError> {
        Self::observe(
            layout.artifacts_root(),
            layout.storage_root().to_owned(),
            layout.writer_lock_path(),
            [Some(layout.generations_root()), Some(layout.runs_root())],
            1,
        )
    }
    pub(crate) fn direct(layout: &DirectLayout) -> Result<Self, NativeError> {
        let mut domain = Self::observe(
            layout.artifact_root_path(),
            layout
                .db_path()
                .parent()
                .ok_or_else(|| invalid("reference_destination_parent_missing"))?
                .to_owned(),
            layout.writer_lock_path(),
            [None, None],
            2,
        )?;
        let addresses = [
            layout.db_path().to_owned(),
            layout.manifest_path().to_owned(),
        ];
        reference_domain::record_direct_address(&mut domain, addresses);
        Ok(domain)
    }
}

/// Create the managed destination before another coordination path creates
/// it. Only the original directory creator can seed the reference epoch.
pub(crate) fn initialize_fresh_managed_domain(layout: &ManagedLayout) -> Result<bool, NativeError> {
    birth::initialize_destination(
        Some(layout.storage_root()),
        || layout.ensure_roots(),
        || layout.writer_lock_path(),
        || ReferenceDomain::managed(layout),
    )
}

/// A Direct pair shares a creation boundary only when both destinations
/// are beneath the same parent directory.
pub(crate) fn initialize_fresh_direct_domain(layout: &DirectLayout) -> Result<bool, NativeError> {
    birth::initialize_destination(
        registration::common_parent(layout.db_path(), layout.manifest_path()),
        || ArtifactUseLease::ensure_root(&layout.artifact_root_path()),
        || layout.writer_lock_path(),
        || ReferenceDomain::direct(layout),
    )
}

pub(crate) fn register_direct_pair(layout: &DirectLayout) -> Result<(), NativeError> {
    registration::pair(
        layout.db_path(),
        layout.manifest_path(),
        layout.registration_path(),
    )
}
