use super::*;

pub(super) fn write(
    acc: &StagingAccumulator,
    connectors: SortedSpool<ConnectorRecord>,
) -> Result<(Vec<String>, usize), NativeError> {
    let mut connector_sink = ConnectorSink::new(
        &acc.staging_dir,
        acc.output_chunk_limit,
        acc.metrics.clone(),
    );
    let mut connector_stream = connectors.finish()?;
    let mut previous_connector_key = None;
    while let Some(connector) = connector_stream.next()? {
        let key = connector.sort_key();
        if previous_connector_key.as_ref() == Some(&key) {
            continue;
        }
        connector_sink.push(&connector)?;
        previous_connector_key = Some(key);
    }
    connector_sink.finish()
}
