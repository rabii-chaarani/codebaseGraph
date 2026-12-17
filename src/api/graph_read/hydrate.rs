use super::*;
pub(super) fn hydrate_sidecar_hit(
    conn: &Connection,
    ranked: crate::search_index::RankedDocument,
) -> Result<Option<SearchHitRow>, String> {
    let statement = format!(
        "MATCH (node:`{}` {{id: '{}'}}) RETURN node.id, node.label, node.qualified_name, node.path, node.line_start, node.line_end, node.summary, node.grammar_version, node.tree_sitter_node_type LIMIT 1",
        cypher_identifier(&ranked.node_type),
        cypher_single_quoted(&ranked.id),
    );
    let mut result = conn
        .query(&statement)
        .map_err(|error| format!("failed to hydrate sidecar search result: {error}"))?;
    let Some(row) = result.next() else {
        return Ok(None);
    };
    Ok(Some(SearchHitRow::from_row(
        &row,
        ranked.node_type,
        ranked.score,
        ranked.index_order,
        ranked.layer,
    )))
}
