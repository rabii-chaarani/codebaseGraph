use super::*;
pub(super) fn write_final_index(
    database_path: &Path,
    occurrences_path: &Path,
) -> Result<(u64, u64), NativeError> {
    let mut occurrences = OccurrenceReader::open(occurrences_path)?;
    let lexicon_path = sidecar_path(database_path, LEXICON_SUFFIX);
    let postings_path = sidecar_path(database_path, POSTINGS_SUFFIX);
    let mut lexicon = BufWriter::new(File::create(&lexicon_path)?);
    let mut postings = BufWriter::new(File::create(&postings_path)?);
    write_magic(&mut lexicon, LEXICON_MAGIC)?;
    write_magic(&mut postings, POSTINGS_MAGIC)?;

    let term_count = terms::emit(&mut occurrences, &mut lexicon, &mut postings)?;
    lexicon.flush()?;
    postings.flush()?;
    drop((lexicon, postings));

    Ok((term_count, size::size(lexicon_path, postings_path)?))
}
