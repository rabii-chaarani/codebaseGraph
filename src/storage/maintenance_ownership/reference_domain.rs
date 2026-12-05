//! Identifies the configured destination and the physical roots whose
//! references are visible to maintenance. This is observational evidence.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::storage::locks::FileIdentity;

mod address;
mod observe;
mod revalidate;
pub(super) mod workspace;

pub(super) use address::record_direct_address;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct ReferenceScopeRecord {
    pub(super) kind: u8,
    pub(super) destination: FileIdentity,
    pub(super) writer: FileIdentity,
    pub(super) address: [u8; 32],
    pub(super) reference_roots: [Option<FileIdentity>; 2],
}

/// Observational scope, not authority or a coverage-creation permit.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ReferenceDomain {
    pub(super) artifact_root: PathBuf,
    pub(super) artifact_identity: Option<FileIdentity>,
    pub(super) use_identity: Option<FileIdentity>,
    pub(super) destination_root: PathBuf,
    pub(super) writer_path: PathBuf,
    pub(super) raw_address: Option<[PathBuf; 2]>,
    pub(super) reference_roots: [Option<PathBuf>; 2],
    pub(super) scope: ReferenceScopeRecord,
}

impl ReferenceDomain {
    pub(crate) fn same_scope(&self, other: &Self) -> bool {
        // The artifact tree and its coordination file may have been created
        // or replaced independently of the database and writer lock.
        self.scope == other.scope
            && self.artifact_identity == other.artifact_identity
            && self.use_identity == other.use_identity
    }

    pub(crate) fn artifact_root(&self) -> &Path {
        &self.artifact_root
    }
}
