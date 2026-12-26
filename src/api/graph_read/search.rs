use super::*;
pub(crate) fn execute_graph_search(
    db_path: &Path,
    manifest_path: &Path,
    options: &GraphSearchRequest,
) -> Result<Vec<serde_json::Value>, String> {
    let backend = search_backend_metadata(manifest_path)?;
    let _legacy = backend.is_none().then(session::legacy_guard);
    let db = if backend.is_none() {
        session::isolated(db_path)?
    } else {
        session::search_database(db_path)?
    };
    let conn =
        Connection::new(&db).map_err(|error| format!("failed to connect to graph: {error}"))?;
    session::watch::run(&conn, || {
        let candidate_limit = options.limit.clamp(10, 50);
        let (semantic_hits, syntax_hits) = match backend {
            Some(metadata) => search_sidecar(&conn, db_path, &metadata, options, candidate_limit)?,
            None => search_ladybug_fts(&conn, options, candidate_limit)?,
        };
        let hits = select_search_hits(options, semantic_hits, syntax_hits);
        hits.into_iter()
            .map(|hit| hit.context_payload(&conn, options))
            .collect()
    })
}

mod enrich;
