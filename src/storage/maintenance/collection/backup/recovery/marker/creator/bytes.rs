use crate::storage::locks::read_fixed_range;
use crate::storage::maintenance::collection::backup::{changed, File, FixedControlError};

pub(super) fn require(file: &File, expected: &[u8; 512]) -> Result<(), FixedControlError> {
    let mut wire = [0; 512];
    read_fixed_range(file, 0, &mut wire)?;
    if wire != *expected {
        return Err(changed());
    }
    Ok(())
}
