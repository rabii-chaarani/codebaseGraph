use super::*;
use crate::search_index::model::{DocumentStat, SearchLayer};
pub(in crate::search_index) fn read_document_stat_at(
    file: &mut File,
    header_bytes: u64,
    document_id: u64,
) -> Result<DocumentStat, NativeError> {
    let offset = document_id
        .checked_mul(crate::search_index::model::DOCUMENT_STAT_BYTES)
        .and_then(|value| value.checked_add(header_bytes))
        .ok_or_else(|| {
            NativeError::InvalidInput("search document-stat offset overflow".to_string())
        })?;
    file.seek(SeekFrom::Start(offset))?;
    let length = read_u32(file)?;
    let index_order = read_u32(file)?;
    let mut layer = [0_u8; 4];
    file.read_exact(&mut layer)?;
    let layer = SearchLayer::from_code(layer[0]).ok_or_else(|| {
        NativeError::InvalidInput(format!("invalid search document layer code {}", layer[0]))
    })?;
    Ok(DocumentStat {
        length,
        index_order,
        layer,
    })
}
