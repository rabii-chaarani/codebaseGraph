use super::*;
use std::{
    fs::File,
    io::Write,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

pub(super) fn write(path: &Path, content: &str) -> Result<PathBuf, AuthoringError> {
    let temp_path = unique_temp_path(path);
    let mut file = File::create(&temp_path)
        .map_err(|error| AuthoringError::io("create temporary file", &display_path(path), error))?;
    file.write_all(content.as_bytes())
        .map_err(|error| AuthoringError::io("write temporary file", &display_path(path), error))?;
    file.flush()
        .map_err(|error| AuthoringError::io("flush temporary file", &display_path(path), error))?;
    file.sync_all()
        .map_err(|error| AuthoringError::io("sync temporary file", &display_path(path), error))?;
    drop(file);
    Ok(temp_path)
}
fn unique_temp_path(path: &Path) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let counter = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
    let name = path
        .file_name()
        .map(|value| value.to_string_lossy())
        .unwrap_or_default();
    path.with_file_name(format!(".{name}.tmp-{nonce}-{counter}"))
}
