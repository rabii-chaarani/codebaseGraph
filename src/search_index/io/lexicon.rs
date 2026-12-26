use super::*;
use crate::search_index::model::LexiconEntry;
pub(in crate::search_index) fn read_lexicon_entry(
    reader: &mut impl Read,
    max_term_bytes: usize,
) -> Result<Option<LexiconEntry>, NativeError> {
    let Some(length) = read_optional_u32(reader)? else {
        return Ok(None);
    };
    let length = length as usize;
    let bytes =
        crate::search_index::io::read_term_bytes(reader, length, max_term_bytes, "lexicon")?;
    let term = String::from_utf8(bytes).map_err(|error| {
        NativeError::InvalidInput(format!("invalid UTF-8 search term: {error}"))
    })?;
    Ok(Some(LexiconEntry {
        term,
        postings_offset: read_u64(reader)?,
        document_frequency: read_u32(reader)?,
    }))
}
