mod file;
mod lease;

use super::Entry;
use crate::storage::locks::{
    FixedControlError, FixedControlScratch, FixedLockedFile, RootedDirectory,
};
use crate::storage::maintenance::collection::budget::MutationGrant;
use std::path::Path;

pub(in crate::storage::maintenance::legacy::bootstrap) fn lock_entry(
    path: &Path,
    entry: Entry,
    parent: &RootedDirectory,
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
) -> Result<(FixedLockedFile, bool), FixedControlError> {
    grant.take_entry()?;
    let (file, created) = file::open(path, entry.stamp, parent, scratch)?;
    Ok((lease::exclusive(file)?, created))
}
