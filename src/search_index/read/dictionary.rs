use super::*;
pub(super) fn validate_lexicon_and_postings(
    database_path: &Path,
    metadata: &SearchBackendMetadata,
) -> Result<(), NativeError> {
    let mut lexicon = BufReader::new(File::open(sidecar_path(database_path, LEXICON_SUFFIX))?);
    let mut postings = File::open(sidecar_path(database_path, POSTINGS_SUFFIX))?;
    read_magic(&mut lexicon, LEXICON_MAGIC)?;
    read_magic(&mut postings, POSTINGS_MAGIC)?;
    let postings_length = postings.metadata()?.len();

    let (term_count, expected_offset) = entries::scan(&mut lexicon, &mut postings, metadata)?;
    if term_count != metadata.term_count || expected_offset != postings_length {
        return Err(invalid(
            "search lexicon/postings counts do not match metadata",
        ));
    }
    Ok(())
}
