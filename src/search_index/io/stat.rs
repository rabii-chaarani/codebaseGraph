use super::*;
use crate::search_index::model::DocumentStat;
pub(in crate::search_index) fn write_document_stat(
    writer: &mut impl Write,
    stat: &DocumentStat,
) -> Result<(), NativeError> {
    write_u32(writer, stat.length)?;
    write_u32(writer, stat.index_order)?;
    writer.write_all(&[stat.layer.code(), 0, 0, 0])?;
    Ok(())
}
