use super::*;

pub(super) fn stage(
    acc: &StagingAccumulator,
    files: &WorkingFiles,
    mut resolved_stream: SortedStream<ResolvedEndpoint>,
) -> Result<(Tables, SortedSpool<ConnectorRecord>), NativeError> {
    let mut merged_edge_reader = RecordFileReader::open(&files.merged)?;
    let mut edges = acc.json_table();
    let mut connectors = acc.spool("connectors")?;
    let mut accepted_edge_ids = acc.spool("accepted-edge-ids")?;
    acc.write_edges(
        &mut merged_edge_reader,
        &mut resolved_stream,
        &mut edges,
        &mut accepted_edge_ids,
        &mut connectors,
    )?;
    drop(merged_edge_reader);
    fs::remove_file(&files.merged)?;
    let (statements, rows) = edges.finish()?;

    let unique = distinct::edges(accepted_edge_ids)?;
    Ok((
        Tables {
            statements,
            rows,
            unique,
        },
        connectors,
    ))
}
