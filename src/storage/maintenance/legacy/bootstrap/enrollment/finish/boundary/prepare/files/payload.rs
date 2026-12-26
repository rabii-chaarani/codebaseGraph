use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedControlScratch, FixedFileStamp,
};
use crate::storage::maintenance::collection::budget::MutationGrant;
use std::path::Path;
use {
    crate::storage::maintenance::legacy::bootstrap::checked_entry,
    crate::storage::maintenance::legacy::bootstrap::Entry,
};

pub(super) fn read(
    path: &Path,
    entry: Entry,
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
) -> Result<FixedFileStamp, FixedControlError> {
    let file = checked_entry(path, entry, scratch, grant)?;
    FixedFileStamp::capture(&file, Kind::File)
}
