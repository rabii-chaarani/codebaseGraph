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
    if length > MAX_TERM_BYTES {
        return Err(NativeError::InvalidInput(format!(
            "search occurrence term exceeds limit: {length} > {MAX_TERM_BYTES}"
        )));
    }
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(length).map_err(|error| {
        NativeError::Io(std::io::Error::other(format!(
            "search occurrence allocation failed: {error}"
        )))
    })?;
    bytes.resize(length, 0);
    reader.read_exact(&mut bytes)?;
    let term = String::from_utf8(bytes).map_err(|error| {
        NativeError::InvalidInput(format!("invalid UTF-8 search occurrence: {error}"))
    })?;
    Ok(term)
}
