use std::io::ErrorKind;

use crate::storage::locks::{created_file_nonce, FixedControlError, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::super::super::directory::empty;
use super::super::super::super::errors::fixed_invalid;
use super::Subject;

pub(super) fn check(
    root: &RootedDirectory,
    subject: &Subject<'_>,
    index: usize,
    name: &[u8],
    bytes: &mut [u8; 4096],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let present = subject.present & (1 << index) != 0;
    match root.open_directory_readonly(name) {
        Ok(child) if present => {
            if child.identity() != subject.spec.entries[index]
                || created_file_nonce(&child.pin_handle()?)?
                    != Some(subject.spec.directory_nonces[index - 13])
            {
                return Err(fixed_invalid());
            }
            grant.take_entry()?;
            empty(&child, bytes)
        }
        Err(error) if !present && error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
        _ => Err(fixed_invalid()),
    }
}
