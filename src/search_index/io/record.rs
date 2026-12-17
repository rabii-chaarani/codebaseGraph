use super::*;
use crate::search_index::model::SearchDocument;
pub(in crate::search_index) fn read_document_at(
    file: &mut File,
    offset: u64,
    max_record_bytes: usize,
) -> Result<SearchDocument, NativeError> {
    file.seek(SeekFrom::Start(offset))?;
    let length = read_u32(file)? as usize;
    if length > max_record_bytes {
        return Err(NativeError::InvalidInput(format!(
            "search document record exceeds configured read limit: {length} > {max_record_bytes}"
        )));
    }
    let mut encoded = Vec::new();
    encoded.try_reserve_exact(length).map_err(|error| {
        NativeError::Io(io::Error::other(format!(
            "search document allocation failed: {error}"
        )))
    })?;
    encoded.resize(length, 0);
    file.read_exact(&mut encoded)?;
    Ok(serde_json::from_slice(&encoded)?)
}
