use super::*;
pub(super) fn validate(
    db_path: &Path,
    manifest: &NativeManifest,
    response: &NativeSyntaxMaterializationResponse,
) -> Result<(), String> {
    if let Some(search_backend) = manifest.search_backend.as_ref() {
        crate::search_index::validate(db_path, search_backend).map_err(|error| {
            format!(
                "published search sidecar for {} is invalid: {error}",
                db_path.display()
            )
        })?;
    }

    let node_count = crate::api::graph_read::count_graph_nodes(db_path)?;
    let edge_count = crate::api::graph_read::count_graph_edges(db_path)?;
    counts(
        node_count,
        edge_count,
        (response.node_rows + response.edge_rows) as u64,
        response.connector_rows as u64,
    )
}
pub(super) fn counts(
    node_count: u64,
    edge_count: u64,
    expected_physical_nodes: u64,
    expected_physical_edges: u64,
) -> Result<(), String> {
    if node_count != expected_physical_nodes || edge_count != expected_physical_edges {
        return Err(format!(
            "published graph counts were nodes={node_count}, edges={edge_count}; expected physical nodes={expected_physical_nodes}, edges={expected_physical_edges}"
        ));
    }
    Ok(())
}
