use super::*;

pub(super) fn emit(
    connectors: &mut SortedSpool<ConnectorRecord>,
    edge: MergedEdge,
    source: ResolvedEndpoint,
    target: ResolvedEndpoint,
) -> Result<(), NativeError> {
    connectors.push(&ConnectorRecord {
        relation: edge.table.clone(),
        side: EndpointSide::Source,
        from_type: source.node_type,
        to_type: edge.table.clone(),
        from_id: edge.row.source_id.clone(),
        to_id: edge.id.clone(),
        role: "source".to_string(),
    })?;
    connectors.push(&ConnectorRecord {
        relation: edge.table.clone(),
        side: EndpointSide::Target,
        from_type: edge.table.clone(),
        to_type: target.node_type,
        from_id: edge.id,
        to_id: edge.row.target_id.clone(),
        role: "target".to_string(),
    })?;
    Ok(())
}
pub(super) fn write_merged_edge(
    writer: &mut RecordFileWriter<MergedEdge>,
    endpoints: &mut SortedSpool<EndpointRequest>,
    table: String,
    id: String,
    row: EdgeStagedRow,
) -> Result<(), NativeError> {
    endpoints.push(&EndpointRequest {
        node_id: row.source_id.clone(),
        relation: table.clone(),
        edge_id: id.clone(),
        side: EndpointSide::Source,
    })?;
    endpoints.push(&EndpointRequest {
        node_id: row.target_id.clone(),
        relation: table.clone(),
        edge_id: id.clone(),
        side: EndpointSide::Target,
    })?;
    writer.push(&MergedEdge { table, id, row })
}
