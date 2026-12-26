use super::*;
pub(super) fn purge_cache(repo_root: &Path) {
    let Ok(entries) = fs::read_dir(cache_dir(repo_root)) else {
        return;
    };
    let cutoff = now_unix_ms().saturating_sub(CACHE_MAX_AGE.as_millis() as u64);
    for entry in entries.flatten() {
        let path = entry.path();
        if path.file_name() == Some(std::ffi::OsStr::new(CACHE_CLAIM_LOCK_NAME)) {
            continue;
        }
        let Ok(value) = fs::read_to_string(&path).and_then(|text| {
            serde_json::from_str::<Value>(&text)
                .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
        }) else {
            continue;
        };
        if value.get("timestamp").and_then(Value::as_u64).unwrap_or(0) < cutoff {
            let _ = fs::remove_file(path);
        }
    }
}
