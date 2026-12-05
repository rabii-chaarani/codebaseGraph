use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedControlScratch, FixedFileStamp,
};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_bootstrap::{checked_entry, Entry};
use std::path::Path;

pub(super) fn read(
    path: &Path,
    entry: Entry,
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
) -> Result<FixedFileStamp, FixedControlError> {
    let file = checked_entry(path, entry, scratch, grant)?;
    FixedFileStamp::capture(&file, Kind::File)
}
