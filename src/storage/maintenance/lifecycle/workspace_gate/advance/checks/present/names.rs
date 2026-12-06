use std::io::ErrorKind;

use crate::storage::locks::{FixedControlError, RootedDirectory};
use {
    crate::storage::maintenance::collection::budget::MutationGrant,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};

use super::super::super::super::errors::fixed_invalid;
use super::NAMES;

pub(super) fn check<'a>(
    root: &RootedDirectory,
    visit: &'a mut ReservedBytes,
    grant: &mut MutationGrant,
) -> Result<&'a mut [u8; 4096], FixedControlError> {
    let bytes: &mut [u8; 4096] = visit
        .as_mut_slice()
        .try_into()
        .map_err(|_| fixed_invalid())?;
    root.visit_entries(bytes, &mut |name| {
        grant
            .take_entry()
            .map_err(|_| std::io::Error::from(ErrorKind::WouldBlock))?;
        if NAMES.contains(&name) {
            Ok(())
        } else {
            Err(ErrorKind::InvalidData.into())
        }
    })?;
    Ok(bytes)
}
