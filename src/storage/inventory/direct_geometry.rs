use std::path::{Path, PathBuf};

use crate::storage::layout::direct::bundle::artifact_root_for;
use crate::storage::layout::sidecars::{direct_bundle_paths, DIRECT_DB_SIDECAR_SUFFIXES};

use super::DirectPair;

pub(super) fn artifact_root(pair: &DirectPair) -> PathBuf {
    artifact_root_for(&pair.database, &pair.manifest)
}

pub(super) fn bundle_paths(base: &Path) -> Vec<PathBuf> {
    direct_bundle_paths(base)
}

pub(super) fn sidecars(base: &Path) -> impl Iterator<Item = PathBuf> + '_ {
    DIRECT_DB_SIDECAR_SUFFIXES.iter().map(|suffix| {
        let mut path = base.as_os_str().to_os_string();
        path.push(".");
        path.push(suffix);
        path.into()
    })
}

pub(super) fn matches_bundle_name(base: &[u8], name: &[u8]) -> bool {
    name == base
        || name
            .strip_prefix(base)
            .and_then(|suffix| suffix.strip_prefix(b"."))
            .is_some_and(|suffix| {
                DIRECT_DB_SIDECAR_SUFFIXES
                    .iter()
                    .any(|name| suffix == name.as_bytes())
            })
}
