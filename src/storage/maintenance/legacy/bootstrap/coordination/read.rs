use crate::storage::locks::{read_fixed_range, FixedControlError, COORDINATION_HEADER_BYTES};
use std::fs::File;

pub(in crate::storage::maintenance::legacy::bootstrap) fn raw_coordination(
    file: &File,
) -> Result<[u8; COORDINATION_HEADER_BYTES], FixedControlError> {
    let mut header = [0; COORDINATION_HEADER_BYTES];
    read_fixed_range(file, 0, &mut header)?;
    Ok(header)
}
