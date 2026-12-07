use std::fs::File;

use crate::storage::locks::{file_identity, FixedControlError};
use crate::storage::maintenance::lifecycle::controls::PublisherBinding;

use super::super::super::super::errors::{fixed_invalid, fixed_native};

pub(super) fn unchanged(
    binding: &PublisherBinding,
    selector: &File,
    slots: &[File; 2],
) -> Result<(), FixedControlError> {
    for (file, id) in [
        (selector, binding.selector),
        (&slots[0], binding.data[0]),
        (&slots[1], binding.data[1]),
    ] {
        if file_identity(file).map_err(fixed_native)? != id {
            return Err(fixed_invalid());
        }
    }
    Ok(())
}
