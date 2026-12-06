mod proof;

use super::Entry;
use crate::storage::locks::{open_fixed_control, FixedControlError, FixedControlScratch};
use crate::storage::maintenance_budget::MutationGrant;
use std::fs::File;
use std::path::Path;

pub(in crate::storage::maintenance_legacy_bootstrap) fn checked_entry(
    path: &Path,
    entry: Entry,
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
) -> Result<File, FixedControlError> {
    grant.take_entry()?;
    let file = open_fixed_control(path, entry.kind, false, scratch)?;
    proof::verify(&file, entry)?;
    Ok(file)
}
