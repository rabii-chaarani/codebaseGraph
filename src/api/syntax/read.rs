use super::*;
use crate::{error::NativeError, scan::confined::Sources};
fn failure(error: NativeError) -> ApiError {
    ApiError::new("syntax_read_failed", error.to_string())
}
pub(crate) fn store(root: &Path) -> Result<PathBuf> {
    let path = root.join(".codebaseGraph/syntax-v6");
    for dir in [path.parent().unwrap(), path.as_path()] {
        match dir.symlink_metadata() {
            Ok(m) if !m.is_dir() => return Err(invalid("unsafe syntax store directory")),
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(invalid(e)),
            _ => (),
        }
    }
    Ok(path)
}
pub(super) fn run(id: &str, args: &Value, root: &Path) -> Result<Value> {
    let dir = checked_store(root)?;
    if !dir.join("active").try_exists().map_err(invalid)? {
        if id == "health" {
            return Ok(
                json!({"format":"syntax-v6","generation":null,"graph_readable":false,"freshness":"unknown","diagnostics":[],"pending_migration":true}),
            );
        }
        return Err(ApiError::new(
            "migration_required",
            "syntax generation unavailable",
        ));
    }
    let snap = SyntaxSnapshot::open(&dir).map_err(failure)?;
    let limit = args["limit"].as_u64().map(|n| n as usize);
    match id {
        "health" => health(&snap, root),
        "query" => query(&snap, root, args, limit.unwrap_or(100)),
        "context" => context(&snap, args, limit.unwrap_or(3)),
        _ => search(&snap, args, limit.unwrap_or(3)),
    }
}
fn search(s: &SyntaxSnapshot, a: &Value, limit: usize) -> Result<Value> {
    let filters = SyntaxSearch {
        keyword: a["query"].as_str(),
        label: a["label"].as_str(),
        kind: a["kind"].as_str(),
        path: a["path"].as_str(),
    };
    Ok(json!(syntax_search(s, filters, limit).map_err(failure)?))
}
fn context(s: &SyntaxSnapshot, a: &Value, limit: usize) -> Result<Value> {
    if let Some(id) = a.get("node_id") {
        let id = serde_json::from_value(id.clone()).map_err(invalid)?;
        let relation = a
            .get("relation")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(invalid)?
            .unwrap_or(SyntaxRelation::Current);
        return Ok(json!(
            syntax_context(s, &id, relation, limit).map_err(failure)?
        ));
    }
    let byte = a["byte"].as_u64().ok_or_else(|| invalid("missing byte"))?;
    let hit = syntax_enclosing(s, string(a, "path")?, byte as usize).map_err(failure)?;
    Ok(json!({"nodes":hit.into_iter().collect::<Vec<_>>(),"truncated":false}))
}
fn query(s: &SyntaxSnapshot, root: &Path, a: &Value, limit: usize) -> Result<Value> {
    let language = string(a, "language")?;
    let token = cancel::current();
    let request = SyntaxQuery {
        language,
        fingerprint: syntax_fingerprint(language)?,
        query: string(a, "query")?,
        path: a["path"].as_str(),
        limit,
        deadline: Instant::now() + Duration::from_secs(30),
        cancelled: &token,
    };
    let mut session = SyntaxQuerySession::new(s, root, 0).map_err(failure)?;
    Ok(json!(session.execute(request).map_err(failure)?))
}
fn health(s: &SyntaxSnapshot, root: &Path) -> Result<Value> {
    let sources = Sources::open(root).map_err(failure)?;
    let mut diagnostics = Vec::new();
    let mut fresh = true;
    for file in s.indexed_files() {
        cancel::check().map_err(invalid)?;
        let tree = s.tree(file.path).map_err(failure)?.tree;
        if tree.nodes[0].has_error || !tree.missing_tokens.is_empty() {
            diagnostics.push(file.path);
        }
        fresh &= matches!(
            sources.verified(file.path, file.source, || cancel::check().is_err()),
            Ok(Some(_))
        );
    }
    Ok(
        json!({"format":"syntax-v6","generation":crate::hash::hex_lower(&s.generation()),"graph_readable":true,"freshness":if fresh {"indexed_sources_match"}else{"stale_or_unavailable"},"diagnostics":diagnostics,"pending_migration":false}),
    )
}

pub(crate) fn checked_store(root: &Path) -> Result<PathBuf> {
    let dir = store(root)?;
    crate::api::materialization::check_receipt(root, &dir).map_err(failure)?;
    Ok(dir)
}
