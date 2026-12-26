use crate::storage::locks::{FixedControlError, FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::transport::names::{BINDING, DATA};

pub(super) fn unchanged(
    root: &RootedDirectory,
    stamps: &[FixedFileStamp; 4],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    // The held selector cannot change beneath the already prepared images.
    for (index, name) in [(0, BINDING), (2, DATA[0]), (3, DATA[1])] {
        grant.take_entry()?;
        stamps[index].recheck(&root.open_readonly_file(name)?)?;
    }

    Ok(())
}
