use super::*;
pub(super) fn search_sidecar(
    conn: &Connection,
    db_path: &Path,
    metadata: &SearchBackendMetadata,
    options: &GraphSearchRequest,
    candidate_limit: usize,
) -> Result<(Vec<SearchHitRow>, Vec<SearchHitRow>), String> {
    let layer = |name| search_layer(conn, db_path, metadata, options, candidate_limit, name);
    Ok((layer("semantic")?, layer("syntax")?))
}
fn search_layer(
    conn: &Connection,
    db_path: &Path,
    metadata: &SearchBackendMetadata,
    options: &GraphSearchRequest,
    candidate_limit: usize,
    layer: &str,
) -> Result<Vec<SearchHitRow>, String> {
    let mut hits = Vec::new();
    if search_layer_includes(&options.layer, layer) {
        for hit in
            crate::search_index::search(db_path, metadata, &options.query, layer, candidate_limit)
                .map_err(|error| error.to_string())?
        {
            if let Some(hit) = hydrate_sidecar_hit(conn, hit)? {
                hits.push(hit);
            }
        }
    }
    Ok(hits)
}
