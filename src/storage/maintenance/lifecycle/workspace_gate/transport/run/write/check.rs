use std::fs::File;

use crate::storage::locks::{read_fixed_range, FixedControlError};
use crate::storage::maintenance::lifecycle::controls::SELECTOR_BYTES;

use super::super::super::super::errors::fixed_invalid;

pub(super) fn written(file: &File, offset: u64, image: &[u8]) -> Result<(), FixedControlError> {
    let mut verify = [0; SELECTOR_BYTES];
    read_fixed_range(file, offset, &mut verify[..image.len()])?;
    if &verify[..image.len()] != image {
        return Err(fixed_invalid());
    }

    Ok(())
}
