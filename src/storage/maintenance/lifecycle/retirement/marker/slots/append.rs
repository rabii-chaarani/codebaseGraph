mod persist;

use super::{invalid, last_record, File, Header, NativeError, Record, BLOCK};

pub(in crate::storage::maintenance::lifecycle::retirement) fn append_record(
    file: &mut File,
    header: Header,
    mut record: Record,
) -> Result<(), NativeError> {
    if file.metadata()?.len() != 3 * BLOCK as u64 {
        return Err(invalid("direct_marker_size_unknown_preserved"));
    }
    let old = last_record(file, header)?;
    record.generation = old
        .map_or(Some(1), |record| record.generation.checked_add(1))
        .ok_or_else(|| invalid("direct_marker_generation_exhausted"))?;
    persist::write(file, header, record)
}
