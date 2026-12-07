mod collect;
mod entries;
mod scan;

pub(crate) use self::collect::collect_registry;

use super::lifecycle::LifecycleProbe;
use std::path::Path;

/// Missing registries are inactive. Existing unproven evidence is retained.
/// Retirement is written only while holding an existing guardian lease.
pub(crate) fn probe_registry(root: &Path) -> Result<bool, String> {
    scan::probe_registry_mode(root, LifecycleProbe::Retire)
}

/// Final closure check under the actual workspace startup gate. Every marker
/// must already exist; this path never creates files or reacquires that gate.
pub(crate) fn ensure_retired_registry_empty(root: &Path) -> Result<(), String> {
    match scan::probe_registry_mode(root, LifecycleProbe::VerifyRetired)? {
        true => Ok(()),
        false => Err(format!(
            "containment_unknown: registry {} is not retired and empty",
            root.display()
        )),
    }
}

pub(crate) fn ensure_registry_empty(root: &Path) -> Result<(), String> {
    match probe_registry(root) {
        Ok(true) => Ok(()),
        Ok(false) => Err(format!(
            "containment_unknown: protected phase registry {} is not proven empty",
            root.display()
        )),
        Err(error) => Err(format!(
            "containment_unknown: cannot verify protected phase registry {}: {error}",
            root.display()
        )),
    }
}
