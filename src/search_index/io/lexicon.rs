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
    if length > max_term_bytes {
        return Err(NativeError::InvalidInput(format!(
            "search lexicon term exceeds limit: {length} > {max_term_bytes}"
        )));
    }
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(length).map_err(|error| {
        NativeError::Io(io::Error::other(format!(
            "search lexicon allocation failed: {error}"
        )))
    })?;
    bytes.resize(length, 0);
    reader.read_exact(&mut bytes)?;
    let term = String::from_utf8(bytes).map_err(|error| {
        NativeError::InvalidInput(format!("invalid UTF-8 search term: {error}"))
    })?;
    Ok(Some(LexiconEntry {
        term,
        postings_offset: read_u64(reader)?,
        document_frequency: read_u32(reader)?,
    }))
}
