pub(in crate::storage::maintenance::lifecycle::retirement) mod append;
pub(super) mod read;
mod select;

use super::codec::{header::Header, record::Record};
use std::fs::File;
use {
    crate::storage::maintenance::lifecycle::retirement::invalid,
    crate::storage::maintenance::lifecycle::retirement::NativeError,
    crate::storage::maintenance::lifecycle::retirement::BLOCK,
};

pub(in crate::storage::maintenance::lifecycle::retirement) fn last_record(
    file: &mut File,
    header: Header,
) -> Result<Option<Record>, NativeError> {
    if file.metadata()?.len() != 3 * BLOCK as u64 {
        return Ok(None);
    }
    select::newest([
        read::read_slot(file, header, BLOCK as u64)?,
        read::read_slot(file, header, 2 * BLOCK as u64)?,
    ])
}
