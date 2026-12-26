use std::path::{Path, PathBuf};

use super::direct_geometry;

use super::paths::{physically_within, real_path};
use super::{DirectPair, MaintenanceTarget};

pub(crate) fn default_direct(target: &MaintenanceTarget) -> DirectPair {
    DirectPair {
        database: target.state_root.join(format!(
            "{}_graph.ldb",
            repository_name(&target.repository_root)
        )),
        manifest: target.state_root.join("manifest.json"),
    }
}
pub(super) fn repository_name(root: &Path) -> String {
    let normalized: String = root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("repository")
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = normalized.trim_matches(['.', '_', '-']);
    if trimmed.is_empty() {
        "repository".into()
    } else {
        trimmed.into()
    }
}
fn managed_direct_roles_overlap(
    storage: &Path,
    direct_paths: &[PathBuf],
    artifacts: &Path,
) -> bool {
    direct_paths
        .iter()
        .map(PathBuf::as_path)
        .chain(std::iter::once(artifacts))
        .filter(|path| real_path(path))
        .any(|path| physically_within(path, storage) || physically_within(storage, path))
}
pub(crate) fn bound_roles_overlap_paths(
    target: &MaintenanceTarget,
    storage: &Path,
    selected: Option<&DirectPair>,
) -> bool {
    let default = default_direct(target);
    let direct = selected.unwrap_or(&default);
    let mut paths = direct_geometry::bundle_paths(&direct.database);
    paths.push(direct.manifest.clone());
    real_path(storage)
        && managed_direct_roles_overlap(storage, &paths, &direct_geometry::artifact_root(direct))
}
