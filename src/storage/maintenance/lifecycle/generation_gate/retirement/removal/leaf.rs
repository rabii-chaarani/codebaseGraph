use crate::error::NativeError;
use crate::storage::locks::{FixedLockedFile, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;

use crate::storage::maintenance::lifecycle::generation_gate::retirement::grant::grant_error;
use crate::storage::maintenance::lifecycle::generation_gate::retirement::removal::names::ControlledNames;

mod acquire;

pub(super) fn lock(
    directory: &RootedDirectory,
    names: &ControlledNames<'_>,
    seen: &[bool; 7],
    grant: &mut MutationGrant,
) -> Result<[Option<FixedLockedFile>; 5], NativeError> {
    let mut held = std::array::from_fn(|_| None);
    for index in 2..7 {
        if seen[index] {
            held[index - 2] = Some(acquire::lock(directory, names[index].0, grant)?);
        }
    }
    Ok(held)
}

pub(super) fn remove(
    directory: &RootedDirectory,
    names: &ControlledNames<'_>,
    seen: &[bool; 7],
    grant: &mut MutationGrant,
) -> Result<(), NativeError> {
    for (index, (name, identity)) in names.iter().enumerate() {
        if seen[index] {
            grant.check_time().map_err(grant_error)?;
            directory.unlink_file(name, identity.unwrap())?;
        }
    }
    Ok(())
}
