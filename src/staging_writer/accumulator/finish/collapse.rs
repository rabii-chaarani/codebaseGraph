use super::*;
pub(super) fn merge_staged_rows(
    raw_stream: &mut SortedStream<RawRecord>,
    nodes: &mut JsonTableSink,
    merged_edges: &mut RecordFileWriter<MergedEdge>,
    node_types: &mut RecordFileWriter<ResolvedNodeType>,
    endpoints: &mut SortedSpool<EndpointRequest>,
) -> Result<usize, NativeError> {
    let mut groups = Groups::default();
    let mut output = Outputs {
        nodes,
        edges: merged_edges,
        types: node_types,
        endpoints,
    };
    while let Some(record) = raw_stream.next()? {
        groups.accept(&mut output, record)?;
    }
    groups.flush_node(output.nodes)?;
    groups.flush_edge(&mut output)?;
    groups.flush_type(output.types)?;
    Ok(groups.count)
}
