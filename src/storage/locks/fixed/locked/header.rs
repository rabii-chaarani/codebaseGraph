use crate::storage::locks::{
    lease::coordination::{read_coordination_header, COORDINATION_HEADER_BYTES},
    FixedControlError, FixedControlKind, FixedFileStamp,
};
use std::fs::File;

pub(in crate::storage::locks) fn matches_held_header(
    file: &File,
    expected: &[u8; COORDINATION_HEADER_BYTES],
) -> Result<bool, FixedControlError> {
    let stamp = FixedFileStamp::capture(file, FixedControlKind::File)?;
    let mut bytes = [0; COORDINATION_HEADER_BYTES];
    if !read_coordination_header(file, &mut bytes)? {
        return Ok(false);
    }
    stamp.recheck(file)?;
    Ok(bytes == *expected)
}
