use super::{DirectLayout, NativeError};
use crate::storage::{
    locks::RootedDirectory,
    maintenance_retirement::marker::{bound_header, codec::record::Record, slots::last_record},
};
use std::fs::File;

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
