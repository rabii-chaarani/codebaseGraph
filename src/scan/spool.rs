mod directory;
use super::{BTreeMap, BTreeSet, NativeError, NativeSyntaxMaterializationRequest, SourceSnapshot};
use directory::create_snapshot_directory;
use std::{
    fs,
    path::{Path, PathBuf},
};
mod copy;
mod stable;
#[cfg(test)]
pub(super) use copy::copy_snapshot;
pub(super) use stable::spool_stable_source;
pub(super) const SOURCE_SNAPSHOT_DIRECTORY: &str = "source-snapshots";

pub(super) fn spool_supported_snapshots(
    request: &NativeSyntaxMaterializationRequest,
    snapshots: &mut BTreeMap<String, SourceSnapshot>,
    supported: &mut BTreeMap<String, SourceSnapshot>,
    required_paths: &BTreeSet<String>,
) -> Result<(), NativeError> {
    if required_paths.is_empty() {
        return Ok(());
    }

    let snapshot_root = Path::new(&request.staging_dir).join(SOURCE_SNAPSHOT_DIRECTORY);
    create_snapshot_directory(&snapshot_root)?;
    for snapshot in supported.values_mut() {
        if !required_paths.contains(&snapshot.path) {
            continue;
        }
        let source_path = PathBuf::from(&snapshot.absolute_path);
        let (snapshot_path, byte_len) = spool_stable_source(
            &source_path,
            &snapshot_root,
            &snapshot.path,
            &snapshot.content_hash,
        )?;
        snapshot.absolute_path = snapshot_path.to_string_lossy().into_owned();
        snapshot.byte_len = byte_len;
        snapshots.insert(snapshot.path.clone(), snapshot.clone());
    }
    Ok(())
}

pub(crate) fn spool_snapshot_for_build(
    request: &NativeSyntaxMaterializationRequest,
    snapshot: &SourceSnapshot,
) -> Result<SourceSnapshot, NativeError> {
    let snapshot_root = Path::new(&request.staging_dir).join(SOURCE_SNAPSHOT_DIRECTORY);
    let current_path = PathBuf::from(&snapshot.absolute_path);
    if current_path.starts_with(&snapshot_root) {
        return Ok(snapshot.clone());
    }
    create_snapshot_directory(&snapshot_root)?;
    let (snapshot_path, byte_len) = spool_stable_source(
        &current_path,
        &snapshot_root,
        &snapshot.path,
        &snapshot.content_hash,
    )?;
    let mut spooled = snapshot.clone();
    spooled.absolute_path = snapshot_path.to_string_lossy().into_owned();
    spooled.byte_len = byte_len;
    Ok(spooled)
}
