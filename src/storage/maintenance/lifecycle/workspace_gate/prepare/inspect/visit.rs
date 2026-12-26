use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance::collection::budget::ReservedBytes;

use super::super::super::directory::known_names;
use super::super::super::errors::fixed_invalid;

pub(super) fn known<'a>(
    directory: &RootedDirectory,
    visit: &'a mut ReservedBytes,
) -> Result<&'a mut [u8; 4096], FixedControlError> {
    let bytes: &mut [u8; 4096] = visit
        .as_mut_slice()
        .try_into()
        .map_err(|_| fixed_invalid())?;
    known_names(directory, bytes)?;
    Ok(bytes)
}
