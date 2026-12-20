use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Return an uncreated path so tests can choose their own creation semantics.
pub(crate) fn unique_temp_dir(prefix: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "{prefix}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock should be after epoch")
            .as_nanos()
    ))
}
