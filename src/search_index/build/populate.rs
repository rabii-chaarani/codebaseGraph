use super::*;
pub(super) fn build_inner(
    request: SearchIndexBuildRequest<'_>,
    run_root: &Path,
) -> Result<SearchIndexBuildResult, NativeError> {
    let schema: SearchSchema =
        serde_json::from_str(include_str!("../../../assets/graph_schema.json"))?;
    let mut occurrences = OccurrenceSorter::new(run_root, request.chunk_bytes)?;

    let mut docs = Documents::create(request)?;
    let (documents, tokens) = indexing::populate(schema, request, &mut occurrences, &mut docs)?;
    docs.finish()?;
    metadata::finish(request, documents, tokens, &mut occurrences)
}
