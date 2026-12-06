use std::io::ErrorKind;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::super::errors::fixed_invalid;
use super::Subject;

pub(super) fn check(
    subject: &Subject<'_>,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    grant.take_entry()?;
    match subject.parent.open_directory_readonly(subject.name()) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
        Ok(_) => Err(fixed_invalid()),
    }
}
