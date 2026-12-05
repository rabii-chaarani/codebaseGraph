use std::path::{Path, PathBuf};

use crate::error::NativeError;
use crate::storage::locks::path_identity;

use super::super::super::directory_identity;
use super::super::{address, ReferenceDomain, ReferenceScopeRecord};

pub(super) fn capture(
    kind: u8,
    destination: &Path,
    writer: &Path,
    roots: &[Option<PathBuf>; 2],
) -> Result<ReferenceScopeRecord, NativeError> {
    Ok(ReferenceScopeRecord {
        kind,
        destination: directory_identity(destination)?,
        writer: path_identity(writer)?,
        address: address::writer(writer),
        reference_roots: [
            roots[0].as_deref().map(directory_identity).transpose()?,
            roots[1].as_deref().map(directory_identity).transpose()?,
        ],
    })
}

impl ReferenceDomain {
    pub(crate) fn allows_runs_root(&self, runs_root: &Path) -> Result<bool, NativeError> {
        // Direct workspaces can be outside the destination parent. Managed
        // workspaces must match the runs root observed with the destination.
        Ok(self.scope.kind != 1
            || self.scope.reference_roots[1] == Some(directory_identity(runs_root)?))
    }
}
