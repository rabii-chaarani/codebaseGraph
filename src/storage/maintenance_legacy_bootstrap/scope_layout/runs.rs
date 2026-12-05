mod contents;

use super::charge;
use crate::storage::locks::{FixedControlError, FixedControlKind as Kind};
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_bootstrap::entry::{capture, Entry};
use crate::storage::maintenance_legacy_guard::LegacyScopeKind;
use std::path::{Path, PathBuf};

pub(super) fn inspect_managed_runs(
    kind: LegacyScopeKind,
    root: &Path,
    memory: &CleanupMemory,
) -> Result<Option<(PathBuf, Entry)>, FixedControlError> {
    if kind == LegacyScopeKind::ManagedGeneration {
        return prepare_empty_runs(root, memory).map(Some);
    }
    Ok(None)
}

pub(in crate::storage::maintenance_legacy_bootstrap) fn prepare_empty_runs(
    root: &Path,
    memory: &CleanupMemory,
) -> Result<(PathBuf, Entry), FixedControlError> {
    let _floor = memory
        .reserve(16384 + root.as_os_str().as_encoded_bytes().len() * 2)
        .map_err(FixedControlError::Resource)?;
    let path = root.join("runs");
    let mut scratch = charge::scratch(memory)?;
    let entry = capture(&path, Kind::Directory, true, &mut scratch)?;
    if let Some(stamp) = entry.stamp {
        contents::verify_empty(&path, stamp)?;
    }
    Ok((path, entry))
}
