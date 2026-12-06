mod observe;

pub(super) use self::observe::existing_marker_if_required;

use super::LifecycleProbe;
use std::{fs, io::Write, path::Path};

pub(super) fn complete_probe(path: &Path, mode: LifecycleProbe) -> Result<bool, String> {
    if matches!(mode, LifecycleProbe::Retire) {
        retire_lifecycle(path)?;
    }
    Ok(true)
}

pub(super) fn retire_lifecycle(path: &Path) -> Result<(), String> {
    let marker = path.join("retired");
    let fresh = match crate::process_lifecycle::FreshLifecycleFile::create(&marker) {
        Ok(fresh) => fresh,
        // Existing tombstones retain their historical no-op behavior and are
        // never converted into creation evidence, including a racing creator.
        Err(_) if fs::symlink_metadata(&marker).is_ok() => return Ok(()),
        Err(error) => return Err(error),
    };
    let mut output =
        crate::storage::maintenance::lifecycle::controls::WorkspaceControlFile::from_created(
            fresh, &marker,
        );
    if let Some(tracked) = output.tracking() {
        let _ = crate::storage::maintenance::lifecycle::origin::record_created_workspace_control(
            tracked,
        );
    }
    output
        .write_all(b"retired-v2\n")
        .map_err(|e| e.to_string())?;
    output.finish_created().map_err(|e| e.to_string())
}
