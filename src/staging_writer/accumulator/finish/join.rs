use super::*;

pub(super) fn resolve(
    endpoint_stream: &mut SortedStream<EndpointRequest>,
    node_type_reader: &mut RecordFileReader<ResolvedNodeType>,
    mut current_node_type: Option<ResolvedNodeType>,
    resolved_endpoints: &mut SortedSpool<ResolvedEndpoint>,
) -> Result<(), NativeError> {
    while let Some(endpoint) = endpoint_stream.next()? {
        while current_node_type
            .as_ref()
            .is_some_and(|node_type| node_type.id < endpoint.node_id)
        {
            current_node_type = node_type_reader.next()?;
        }
        let node_type = current_node_type
            .as_ref()
            .filter(|node_type| node_type.id == endpoint.node_id)
            .ok_or_else(|| endpoint.missing_error())?;
        resolved_endpoints.push(&ResolvedEndpoint {
            relation: endpoint.relation,
            edge_id: endpoint.edge_id,
            side: endpoint.side,
            node_type: node_type.table.clone(),
        })?;
    }
    Ok(())
}
