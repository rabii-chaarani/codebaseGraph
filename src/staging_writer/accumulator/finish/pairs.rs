use super::*;
impl StagingAccumulator {
    pub(super) fn write_edges(
        &self,
        merged_edge_reader: &mut RecordFileReader<MergedEdge>,
        resolved_stream: &mut SortedStream<ResolvedEndpoint>,
        edges: &mut JsonTableSink,
        accepted_edge_ids: &mut SortedSpool<EdgeIdentity>,
        connectors: &mut SortedSpool<ConnectorRecord>,
    ) -> Result<(), NativeError> {
        while let Some(edge) = merged_edge_reader.next()? {
            let (source, target) = resolution::pair(resolved_stream, &edge)?;
            if !self
                .relation_constraints
                .allows(&edge.table, &source.node_type, &target.node_type)
            {
                continue;
            }
            edges.push(&edge.table, &edge.row)?;
            accepted_edge_ids.push(&EdgeIdentity {
                id: edge.id.clone(),
            })?;

            connections::emit(connectors, edge, source, target)?;
        }
        Ok(())
    }
}
