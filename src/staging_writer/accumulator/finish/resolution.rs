use super::*;
pub(super) fn pair(
    resolved_stream: &mut SortedStream<ResolvedEndpoint>,
    edge: &MergedEdge,
) -> Result<(ResolvedEndpoint, ResolvedEndpoint), NativeError> {
    let source =
        take_resolved_endpoint(resolved_stream, &edge.table, &edge.id, EndpointSide::Source)?;
    let target =
        take_resolved_endpoint(resolved_stream, &edge.table, &edge.id, EndpointSide::Target)?;
    Ok((source, target))
}
fn take_resolved_endpoint(
    stream: &mut SortedStream<ResolvedEndpoint>,
    relation: &str,
    edge_id: &str,
    side: EndpointSide,
) -> Result<ResolvedEndpoint, NativeError> {
    let endpoint = stream.next()?.ok_or_else(|| {
        NativeError::InvalidInput(format!(
            "edge {edge_id} is missing its {} endpoint resolution",
            side.as_str()
        ))
    })?;
    check(endpoint, relation, edge_id, side)
}
pub(super) fn check(
    endpoint: ResolvedEndpoint,
    relation: &str,
    edge_id: &str,
    side: EndpointSide,
) -> Result<ResolvedEndpoint, NativeError> {
    if endpoint.relation != relation || endpoint.edge_id != edge_id || endpoint.side != side {
        return Err(NativeError::InvalidInput(format!(
            "edge {edge_id} has inconsistent {} endpoint resolution",
            side.as_str()
        )));
    }
    Ok(endpoint)
}
