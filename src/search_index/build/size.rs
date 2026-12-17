use super::*;
pub(super) fn size(lexicon_path: PathBuf, postings_path: PathBuf) -> Result<u64, NativeError> {
    let bytes = fs::metadata(lexicon_path)?
        .len()
        .checked_add(fs::metadata(postings_path)?.len())
        .ok_or_else(|| NativeError::InvalidInput("search index size overflow".to_string()))?;
    Ok(bytes)
}
