use super::*;
pub(crate) fn execute_graph_context(
    db_path: &Path,
    node_id: &str,
    node_type: &str,
    options: &GraphSearchRequest,
) -> Result<Vec<serde_json::Value>, String> {
    if options.context_limit == 0 || options.budget == 0 {
        return Ok(Vec::new());
    }
    let db = session::search_database(db_path)?;
    let conn =
        Connection::new(&db).map_err(|error| format!("failed to connect to graph: {error}"))?;
    session::watch::run(&conn, || traverse(&conn, node_id, node_type, options))
}
pub(super) fn traverse(
    conn: &Connection<'_>,
    node_id: &str,
    node_type: &str,
    options: &GraphSearchRequest,
) -> Result<Vec<serde_json::Value>, String> {
    let schema = metadata_payload(GRAPH_SCHEMA_JSON)?;
    let (relations, depth_limit) = profile::plan(&schema, options)?;
    if depth_limit == 0 {
        return Ok(Vec::new());
    }
    let mut walk = Traversal::default();
    walk.frontier
        .push_back((node_id.into(), node_type.into(), 0));
    walk.run(
        conn,
        &schema,
        &relations,
        options.context_limit,
        depth_limit,
    )?;
    Ok(order_context_rows(walk.context, options))
}
