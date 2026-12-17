use super::*;
pub(crate) fn execute_graph_search(
    db_path: &Path,
    manifest_path: &Path,
    options: &GraphSearchRequest,
) -> Result<Vec<serde_json::Value>, String> {
    let db = open_ladybug_database_with_config(db_path, SystemConfig::default().read_only(true))
        .map_err(|error| error.to_string())?;
    let conn =
        Connection::new(&db).map_err(|error| format!("failed to connect to graph: {error}"))?;
    let candidate_limit = options.limit.clamp(10, 50);
    let (semantic_hits, syntax_hits) = match search_backend_metadata(manifest_path)? {
        Some(metadata) => search_sidecar(&conn, db_path, &metadata, options, candidate_limit)?,
        None => search_ladybug_fts(&conn, options, candidate_limit)?,
    };
    let hits = select_search_hits(options, semantic_hits, syntax_hits);
    hits.into_iter()
        .map(|hit| hit.context_payload(db_path, options))
        .collect()
}

mod enrich;
