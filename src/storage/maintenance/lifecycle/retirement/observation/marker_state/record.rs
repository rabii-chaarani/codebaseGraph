use super::{DirectLayout, NativeError};
use std::fs::File;
use {
    crate::storage::locks::RootedDirectory,
    crate::storage::maintenance::lifecycle::retirement::marker::bound_header,
    crate::storage::maintenance::lifecycle::retirement::marker::codec::record::Record,
    crate::storage::maintenance::lifecycle::retirement::marker::slots::last_record,
};

pub(super) fn current(
    anchor: &RootedDirectory,
    layout: &DirectLayout,
    file: &mut File,
    key: [u8; 64],
) -> Result<Option<Record>, NativeError> {
    let Ok(Some(header)) = bound_header(anchor, layout, file, key) else {
        return Ok(None);
    };
    let length = file.metadata()?.len();
    let Some(record) = last_record(file, header).ok().flatten() else {
        return Ok(None);
    };
    Ok((file.metadata()?.len() == length).then_some(record))
}
