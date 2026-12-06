use crate::storage::locks::{FixedControlError, FixedFileStamp, RootedDirectory};
use {
    crate::storage::maintenance::collection::budget::MutationGrant,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};

use super::super::super::names::NAMES;
use super::Subject;

mod directory;
mod leaf;
mod names;

pub(super) fn check(
    root: &RootedDirectory,
    subject: &Subject<'_>,
    observed: &[Option<FixedFileStamp>; 16],
    visit: &mut ReservedBytes,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    grant.take_entry()?;
    let bytes = names::check(root, visit, grant)?;
    for (index, name) in NAMES.into_iter().enumerate() {
        grant.take_entry()?;
        if index < 13 {
            leaf::check(root, name, observed[index])?;
        } else {
            directory::check(root, subject, index, name, bytes, grant)?;
        }
    }
    Ok(())
}
