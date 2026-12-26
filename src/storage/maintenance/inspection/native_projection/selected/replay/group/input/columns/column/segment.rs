use super::{ByteSource, CatalogCursor, NativeHeader43Facts, NativeUnknown};
use crate::storage::maintenance::inspection::native_projection::check_selected_segment_ranges;

pub(super) fn count_values<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    field: Option<usize>,
    header: NativeHeader43Facts,
) -> Result<u64, NativeUnknown> {
    let Some(field) = field else {
        return Ok(reader.chunk_data(header.available_pages)?.2.values);
    };
    let segment = reader.string_segment(u64::from(header.data_file_pages))?;
    let expected = if field == 4 { (60, 21) } else { (50, 20) };
    if (segment.logical, segment.physical) != expected {
        return Err(reader.fail(121));
    }
    check_selected_segment_ranges(segment, header)?;
    Ok(segment.parent.values)
}
