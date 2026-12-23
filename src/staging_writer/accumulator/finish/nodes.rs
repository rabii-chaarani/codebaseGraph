use super::*;

pub(super) fn stage(
    acc: &StagingAccumulator,
    files: &WorkingFiles,
    mut raw_stream: SortedStream<RawRecord>,
) -> Result<(Tables, SortedSpool<EndpointRequest>), NativeError> {
    let mut merged_edges = RecordFileWriter::create(&files.merged, acc.metrics.clone())?;
    let mut node_types = RecordFileWriter::create(&files.types, acc.metrics.clone())?;
    let mut endpoints = acc.spool("endpoints")?;
    let mut nodes = acc.json_table();
    let unique = merge_staged_rows(
        &mut raw_stream,
        &mut nodes,
        &mut merged_edges,
        &mut node_types,
        &mut endpoints,
    )?;
    let tables = tables::assembled(nodes.finish_tracked()?, unique);
    merged_edges.finish()?;
    node_types.finish()?;

    Ok((tables, endpoints))
}
