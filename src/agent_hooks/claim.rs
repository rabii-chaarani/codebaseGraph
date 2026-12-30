use super::*;
pub(super) fn try_lock_cache_claim(repo_root: &Path) -> Option<fs::File> {
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(cache_dir(repo_root).join(CACHE_CLAIM_LOCK_NAME))
        .ok()?;
    lock.try_lock_exclusive().ok()?;
    Some(lock)
}

pub(super) fn take_cached_context(repo_root: &Path, session_id: &str) -> Option<String> {
    // Keep the stable lock file open until this cache entry is fully processed.
    let _claim_lock = try_lock_cache_claim(repo_root)?;
    let path = cache_dir(repo_root).join(format!("{}.json", hash_id(session_id)));
    let claim = cache_dir(repo_root).join(format!(
        "{}.claimed.{}.{}.json",
        hash_id(session_id),
        std::process::id(),
        CACHE_CLAIM_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::rename(&path, &claim).ok()?;
    let text = fs::read_to_string(&claim).ok()?;
    let mut value: Value = serde_json::from_str(&text).ok()?;
    if value.get("format").and_then(Value::as_str) != Some(super::cache::FORMAT) {
        return None;
    }
    if value.get("delivered").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let context = value
        .get("bounded_graph_result")
        .and_then(Value::as_str)
        .map(str::to_string)?;
    value["delivered"] = Value::Bool(true);
    let _ = write_json_atomically(&claim, &value);
    Some(context)
}
