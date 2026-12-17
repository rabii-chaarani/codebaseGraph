use super::*;

pub(super) fn scan(
    lexicon: &mut BufReader<File>,
    postings: &mut File,
    metadata: &SearchBackendMetadata,
) -> Result<(u64, u64), NativeError> {
    let mut previous_term: Option<String> = None;
    let mut expected_offset = POSTINGS_MAGIC.len() as u64;
    let mut term_count = 0_u64;
    while let Some(entry) = read_lexicon_entry(lexicon, MAX_TERM_BYTES)? {
        sequence::check(previous_term.as_ref(), expected_offset, &entry)?;
        postings::check(postings, &entry, metadata)?;
        expected_offset = expected_offset
            .checked_add(entry.document_frequency as u64 * POSTING_BYTES)
            .ok_or_else(|| invalid("search postings size overflow"))?;
        previous_term = Some(entry.term);
        term_count = term_count
            .checked_add(1)
            .ok_or_else(|| invalid("search term count overflow"))?;
    }
    Ok((term_count, expected_offset))
}
