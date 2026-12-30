use super::*;

pub(super) const FORMAT: &str = "syntax-v6";

pub(super) fn hash_id(value: &str) -> String {
    let digest = Sha256::digest(value.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub(super) fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .try_into()
        .unwrap_or(u64::MAX)
}

pub(super) fn cache_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".codebaseGraph/agent-hooks/sessions")
}

pub(super) fn write_cache(repo_root: &Path, session_id: &str, prompt: &str, context: &str) {
    let path = cache_dir(repo_root).join(format!("{}.json", hash_id(session_id)));
    let context = truncate_chars(
        &format!("[codebaseGraph advisory]\n{context}"),
        MAX_CONTEXT_CHARS,
    );
    let value = json!({
        "format": FORMAT,
        "prompt_hash": hash_id(prompt),
        "bounded_graph_result": context,
        "delivered": false,
        "timestamp": now_unix_ms(),
    });
    let _ = write_json_atomically(&path, &value);
}
