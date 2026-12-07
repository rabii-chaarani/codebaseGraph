use std::fs::File;
use std::io::{Seek, SeekFrom, Write};

use crate::storage::locks::FixedControlError as Error;
use {
    crate::storage::maintenance::collection::budget::MutationGrant,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

pub(in crate::storage::maintenance::lifecycle::ownership) fn image(
    bytes: &[u8],
    file: &mut File,
    effect_entries: usize,
    grant: &mut MutationGrant,
) -> Result<(), Error> {
    // Reserve the complete effect before starting, including the later
    // independent reopen. The epoch bytes and checksum are already prepared.
    let entries = effect_entries
        .checked_add(2)
        .ok_or(Error::Resource(ResourceLimit::ArithmeticOverflow))?;
    grant.take_entries(entries)?;
    grant.check_time()?;
    file.seek(SeekFrom::Start(0))?;
    file.write_all(bytes)?;
    grant.check_time()?;
    file.sync_all()?;
    grant.check_time()?;
    Ok(())
}
