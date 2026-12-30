use crate::storage::atomic::write_bytes_atomically;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub(super) type FileSnapshots = BTreeMap<PathBuf, Option<Vec<u8>>>;

mod snapshot;
pub(super) use snapshot::*;
mod read;
pub(super) use read::*;
pub(super) fn write_text_atomic(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create config directory {}: {error}",
                parent.display()
            )
        })?;
    }
    let tmp_path = replacement_path(path);
    fs::write(&tmp_path, text).map_err(|error| {
        format!(
            "failed to write temporary config {}: {error}",
            tmp_path.display()
        )
    })?;
    fs::rename(&tmp_path, path)
        .map_err(|error| format!("failed to replace config {}: {error}", path.display()))
}

#[cfg(test)]
#[test]
fn missing_snapshot_is_absent() {
    let dir = std::env::temp_dir();
    let absent = dir.join(format!("cbg-missing-{}", std::process::id()));
    assert_eq!(snapshot::snapshot_file(&absent).unwrap(), None);
}

fn replacement_path(path: &Path) -> PathBuf {
    path.with_extension(format!(
        "{}.tmp",
        path.extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
    ))
}
pub(super) fn check_replacement(path: &Path) -> Result<(), String> {
    let tmp = replacement_path(path);
    match tmp.symlink_metadata() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Ok(m) if m.is_file() => Ok(()),
        _ => Err(format!(
            "failed to write temporary config {}: expected a regular file",
            tmp.display()
        )),
    }
}
