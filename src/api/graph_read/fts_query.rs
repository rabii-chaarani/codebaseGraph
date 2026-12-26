use super::*;
pub(super) fn search_fts_index(
    conn: &Connection,
    node_type: &str,
    index_name: &str,
    query: &str,
    limit: usize,
    index_order: usize,
    layer: &str,
) -> Result<Vec<SearchHitRow>, String> {
    let statement = statement(node_type, index_name, query, limit);
    let mut result = match conn.query(&statement) {
        Ok(result) => result,
        Err(error) if is_missing_search_target_error(&error.to_string()) => return Ok(Vec::new()),
        Err(error) => {
            return Err(format!(
                "failed to search FTS index {index_name} for {node_type}: {error}"
            ));
        }
    };
    Ok(result
        .by_ref()
        .map(|row| decode(&row, node_type, index_order, layer))
        .collect())
}
pub(super) fn is_missing_search_target_error(error: &str) -> bool {
    error.contains("does not exist")
        || error.contains("doesn't have an index")
        || error.contains("Index not found")
}
fn statement(node_type: &str, index_name: &str, query: &str, limit: usize) -> String {
    format!(
        "CALL QUERY_FTS_INDEX('{}', '{}', '{}', TOP := {}) RETURN node.id, node.label, node.qualified_name, node.path, node.line_start, node.line_end, node.summary, node.grammar_version, node.tree_sitter_node_type, score",
        cypher_single_quoted(node_type),
        cypher_single_quoted(index_name),
        cypher_single_quoted(query),
        limit
    )
}
fn decode(row: &[Value], node_type: &str, index_order: usize, layer: &str) -> SearchHitRow {
    SearchHitRow::from_row(
        row,
        node_type.to_string(),
        value_to_f64(row.get(9)),
        index_order,
        layer.to_string(),
    )
}
