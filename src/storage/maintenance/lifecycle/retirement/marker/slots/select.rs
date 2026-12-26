use super::{invalid, NativeError, Record};

pub(super) fn newest(records: [Option<Record>; 2]) -> Result<Option<Record>, NativeError> {
    match records {
        [None, None] => Ok(None),
        [Some(one), None] | [None, Some(one)] if one.generation == 1 => Ok(Some(one)),
        [Some(a), Some(b)] if a.generation.checked_add(1) == Some(b.generation) => Ok(Some(b)),
        [Some(a), Some(b)] if b.generation.checked_add(1) == Some(a.generation) => Ok(Some(a)),
        _ => Err(invalid("direct_marker_ambiguous_slots")),
    }
}
