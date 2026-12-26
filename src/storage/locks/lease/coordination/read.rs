use crate::storage::locks::native_file;
mod verify;

pub(crate) use self::verify::read_coordination_incarnation;

use super::COORDINATION_HEADER_BYTES;
use std::fs::File;

pub(in crate::storage::locks) fn read_coordination_header(
    file: &File,
    bytes: &mut [u8; COORDINATION_HEADER_BYTES],
) -> Result<bool, std::io::Error> {
    if file.metadata()?.len() != COORDINATION_HEADER_BYTES as u64 {
        return Ok(false);
    }
    if !native_file::read_header(file, bytes)? {
        return Ok(false);
    }
    Ok(file.metadata()?.len() == COORDINATION_HEADER_BYTES as u64)
}
