use super::*;
use crate::search_index::model::SearchDocument;
pub(in crate::search_index) fn write_document(
    writer: &mut (impl Write + Seek),
    document: &SearchDocument,
) -> Result<u64, NativeError> {
    let encoded = serde_json::to_vec(document)?;
    if encoded.len() > crate::search_index::model::MAX_DOCUMENT_RECORD_BYTES {
        return Err(NativeError::InvalidInput(
            "search document exceeds sidecar read-format length".into(),
        ));
    }
    let offset = writer.stream_position()?;
    write_u32(writer, encoded.len() as u32)?;
    writer.write_all(&encoded)?;
    Ok(offset)
}
