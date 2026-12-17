use super::*;
pub(super) fn emit(
    occurrences: &mut OccurrenceReader,
    lexicon: &mut impl Write,
    postings: &mut impl Write,
) -> Result<u64, NativeError> {
    let mut state = PostingState {
        offset: POSTINGS_MAGIC.len() as u64,
        ..Default::default()
    };
    while let Some(occurrence) = occurrences.next()? {
        state.accept(occurrence, lexicon, postings)?;
    }
    if state.term.is_some() {
        state.finish_term(lexicon, postings)?;
    }
    Ok(state.count)
}
