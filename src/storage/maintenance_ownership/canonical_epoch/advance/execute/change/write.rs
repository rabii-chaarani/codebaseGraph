use std::fs::File;
use std::io::{Seek, SeekFrom, Write};

use crate::storage::locks::FixedControlError as Error;
use crate::storage::maintenance_budget::{MutationGrant, ResourceLimit};

use super::super::super::super::super::REFERENCE_EPOCH_SIZE;
use super::CanonicalEpochFrame;

pub(in crate::storage::maintenance_ownership::canonical_epoch::advance::execute) fn write_next(
    frame: &CanonicalEpochFrame<'_>,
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
    file.write_all(&frame.bytes[REFERENCE_EPOCH_SIZE..])?;
    grant.check_time()?;
    file.sync_all()?;
    grant.check_time()?;
    Ok(())
}
