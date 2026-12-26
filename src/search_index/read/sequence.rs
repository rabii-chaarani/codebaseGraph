use super::*;

pub(super) fn check(
    previous_term: Option<&String>,
    expected_offset: u64,
    entry: &crate::search_index::model::LexiconEntry,
) -> Result<(), NativeError> {
    if previous_term.is_some_and(|term| term >= &entry.term) {
        return Err(invalid("search lexicon is not strictly sorted"));
    }
    if entry.postings_offset != expected_offset {
        return Err(invalid(
            "search lexicon has a non-contiguous postings offset",
        ));
    }
    Ok(())
}
