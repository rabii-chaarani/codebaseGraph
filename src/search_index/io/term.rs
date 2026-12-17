use super::*;
use crate::search_index::model::LexiconEntry;
pub(in crate::search_index) fn write_lexicon_entry(
    writer: &mut impl Write,
    entry: &LexiconEntry,
) -> Result<(), NativeError> {
    let length = u32::try_from(entry.term.len()).map_err(|_| {
        NativeError::InvalidInput("search lexicon term length exceeds u32".to_string())
    })?;
    write_u32(writer, length)?;
    writer.write_all(entry.term.as_bytes())?;
    write_u64(writer, entry.postings_offset)?;
    write_u32(writer, entry.document_frequency)?;
    Ok(())
}
