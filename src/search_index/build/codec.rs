use super::*;
pub(super) fn write_occurrence(
    writer: &mut impl Write,
    occurrence: &Occurrence,
) -> Result<(), NativeError> {
    let length = u32::try_from(occurrence.term.len())
        .map_err(|_| NativeError::InvalidInput("search term length exceeds u32".to_string()))?;
    write_u32(writer, length)?;
    writer.write_all(occurrence.term.as_bytes())?;
    write_u64(writer, occurrence.document_id)?;
    Ok(())
}

pub(super) fn term(reader: &mut impl Read, length: usize) -> Result<String, NativeError> {
    let bytes =
        crate::search_index::io::read_term_bytes(reader, length, MAX_TERM_BYTES, "occurrence")?;
    let term = String::from_utf8(bytes).map_err(|error| {
        NativeError::InvalidInput(format!("invalid UTF-8 search occurrence: {error}"))
    })?;
    Ok(term)
}
