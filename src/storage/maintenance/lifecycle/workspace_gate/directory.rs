use crate::storage::locks::{FixedControlError, FixedControlProblem, RootedDirectory};

use super::names::NAMES;

pub(super) fn empty(
    directory: &RootedDirectory,
    bytes: &mut [u8; 4096],
) -> Result<(), FixedControlError> {
    let mut found = false;
    directory
        .visit_entries(bytes, &mut |_| {
            found = true;
            Err(std::io::ErrorKind::Interrupted.into())
        })
        .or_else(|error| {
            if found && error.kind() == std::io::ErrorKind::Interrupted {
                Ok(())
            } else {
                Err(error)
            }
        })?;
    if found {
        Err(FixedControlError::Invalid(FixedControlProblem::Busy))
    } else {
        Ok(())
    }
}
pub(super) fn known_names(
    directory: &RootedDirectory,
    bytes: &mut [u8; 4096],
) -> Result<(), FixedControlError> {
    directory.visit_entries(bytes, &mut |name| {
        if NAMES.contains(&name) {
            Ok(())
        } else {
            Err(std::io::ErrorKind::InvalidData.into())
        }
    })?;
    Ok(())
}
