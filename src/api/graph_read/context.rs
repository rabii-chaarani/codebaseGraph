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
    let db = open_ladybug_database_with_config(db_path, SystemConfig::default().read_only(true))
        .map_err(|error| error.to_string())?;
    let conn =
        Connection::new(&db).map_err(|error| format!("failed to connect to graph: {error}"))?;
    let schema = metadata_payload(GRAPH_SCHEMA_JSON)?;
    let (relations, depth_limit) = profile::plan(&schema, options)?;
    if depth_limit == 0 {
        return Ok(Vec::new());
    }
    let mut walk = Traversal::default();
    walk.frontier
        .push_back((node_id.into(), node_type.into(), 0));
    walk.run(
        &conn,
        &schema,
        &relations,
        options.context_limit,
        depth_limit,
    )?;
    Ok(order_context_rows(walk.context, options))
}
