use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static ATOMIC_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub(super) fn temp_path_for(path: &Path) -> PathBuf {
    let seq = ATOMIC_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    temp_path_for_writer(path, std::process::id(), seq)
}

pub(in crate::storage::atomic) fn temp_path_for_writer(
    path: &Path,
    process_id: u32,
    seq: u64,
) -> PathBuf {
    let file_name = path
        .file_name()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|| "temp".to_string());
    path.parent()
        .unwrap_or_else(|| Path::new("."))
        .join(format!(".{file_name}.tmp.{process_id}.{seq}"))
}
