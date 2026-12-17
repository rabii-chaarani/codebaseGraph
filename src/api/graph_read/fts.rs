use super::*;
pub(super) fn search_ladybug_fts(
    conn: &Connection,
    options: &GraphSearchRequest,
    candidate_limit: usize,
) -> Result<(Vec<SearchHitRow>, Vec<SearchHitRow>), String> {
    crate::db_writer::preseed_ladybug_extensions(true).map_err(|error| error.to_string())?;
    conn.query("LOAD fts")
        .map_err(|error| format!("failed to load FTS extension for graph search: {error}"))?;
    let schema = metadata_payload(GRAPH_SCHEMA_JSON)?;

    let mut results = Candidates::default();
    for index in value_array(&schema, "search_indexes") {
        let layer = search_index_layer(index);
        if search_layer_includes(&options.layer, layer) {
            results.query(conn, index, layer, &options.query, candidate_limit)?;
        }
    }
    Ok((results.semantic, results.syntax))
}
#[derive(Default)]
struct Candidates {
    semantic: Vec<SearchHitRow>,
    syntax: Vec<SearchHitRow>,
    order: usize,
}

mod candidates;
