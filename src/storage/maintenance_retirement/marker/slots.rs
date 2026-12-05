pub(in crate::storage::maintenance_retirement) mod append;
pub(super) mod read;
mod select;

use super::codec::{header::Header, record::Record};
use crate::storage::maintenance_retirement::{invalid, NativeError, BLOCK};
use std::fs::File;

pub(in crate::storage::maintenance_retirement) fn last_record(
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
