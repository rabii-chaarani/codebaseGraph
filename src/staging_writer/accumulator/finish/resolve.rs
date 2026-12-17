use super::*;

pub(super) fn resolve(
    acc: &StagingAccumulator,
    files: &WorkingFiles,
    endpoints: SortedSpool<EndpointRequest>,
) -> Result<SortedStream<ResolvedEndpoint>, NativeError> {
    let mut stream = endpoints.finish()?;
    let mut types = RecordFileReader::open(&files.types)?;
    let first = types.next()?;
    let mut resolved = acc.spool("resolved-endpoints")?;
    join::resolve(&mut stream, &mut types, first, &mut resolved)?;
    drop(types);
    fs::remove_file(&files.types)?;
    resolved.finish()
}
