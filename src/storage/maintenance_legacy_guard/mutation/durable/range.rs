use super::super::super::super::locks::{write_fixed_range, FixedControlError};
use super::super::super::super::maintenance_budget::MutationGrant;
use std::fs::File;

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
