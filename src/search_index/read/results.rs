use super::*;

pub(super) fn load(
    database_path: &Path,
    best: Vec<Candidate>,
) -> Result<Vec<RankedDocument>, NativeError> {
    let mut offsets = File::open(sidecar_path(database_path, DOCUMENT_OFFSETS_SUFFIX))?;
    let mut documents = File::open(sidecar_path(database_path, DOCUMENTS_SUFFIX))?;
    read_magic(&mut offsets, DOCUMENT_OFFSETS_MAGIC)?;
    read_magic(&mut documents, DOCUMENTS_MAGIC)?;
    let mut results = Vec::new();
    results.try_reserve_exact(best.len()).map_err(|error| {
        NativeError::Io(std::io::Error::other(format!(
            "search result allocation failed: {error}"
        )))
    })?;
    for candidate in best {
        results.push(fetch::fetch(&mut offsets, &mut documents, candidate)?);
    }
    Ok(results)
}
