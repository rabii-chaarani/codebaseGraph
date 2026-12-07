use crate::storage::maintenance::collection::budget::MutationGrant;
use std::fs::File;
use {crate::storage::locks::write_fixed_range, crate::storage::locks::FixedControlError};

pub(in crate::storage) fn write_range(
    file: &File,
    offset: u64,
    bytes: &[u8],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    grant.check()?;
    write_fixed_range(file, offset, bytes, grant)?;
    grant.take_entry()?;
    file.sync_all()?;
    grant.check()?;
    Ok(())
}
