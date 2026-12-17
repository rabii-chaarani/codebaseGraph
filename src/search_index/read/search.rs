use super::*;
pub(crate) fn search(
    database_path: &Path,
    metadata: &SearchBackendMetadata,
    query: &str,
    layer: &str,
    limit: usize,
) -> Result<Vec<RankedDocument>, NativeError> {
    if limit == 0 || metadata.document_count == 0 {
        return Ok(Vec::new());
    }
    validate_metadata(database_path, metadata, false)?;

    let layer = query::layer(layer)?;
    let lexicon_entries = matching_entries(database_path, query)?;
    if lexicon_entries.is_empty() {
        return Ok(Vec::new());
    }

    let mut cursors = cursors::open(database_path, metadata, &lexicon_entries)?;
    let best = select::best(database_path, metadata, layer, limit, &mut cursors)?;
    results::load(database_path, best)
}
