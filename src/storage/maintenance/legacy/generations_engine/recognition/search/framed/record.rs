use super::{File, FixedControlError};
use crate::storage::maintenance::legacy::generations_engine::invalid;
use std::io::Read;

pub(super) fn read<'a>(
    file: &mut File,
    remaining: &mut u64,
    scratch: &'a mut [u8],
) -> Result<&'a [u8], FixedControlError> {
    if *remaining < 4 {
        return Err(invalid());
    }
    let mut size = [0; 4];
    file.read_exact(&mut size)?;
    *remaining -= 4;
    let len = u32::from_le_bytes(size) as usize;
    if len == 0 || len > scratch.len() || len as u64 > *remaining {
        return Err(invalid());
    }
    let bytes = &mut scratch[..len];
    file.read_exact(bytes)?;
    *remaining -= len as u64;
    Ok(bytes)
}
