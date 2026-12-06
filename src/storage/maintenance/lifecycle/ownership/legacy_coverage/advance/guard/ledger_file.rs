use super::super::Problem;
use super::{Error, FixedFileStamp, MutationGrant, RootedDirectory};
use crate::storage::locks::read_fixed_range;
use std::fs::File;
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::BYTES,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::LEDGER,
};

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::advance) fn open_ledger(
    expected: &Option<([u8; BYTES], FixedFileStamp)>,
    root: &RootedDirectory,
    grant: &mut MutationGrant,
) -> Result<Option<File>, Error> {
    let Some((bytes, stamp)) = expected else {
        return Ok(None);
    };
    let mut read = [0; BYTES];
    grant.take_entry()?;
    let file = root.open_existing(LEDGER)?;
    stamp.recheck(&file)?;
    read_fixed_range(&file, 0, &mut read)?;
    if &read != bytes {
        return Err(Problem::Changed.into());
    }
    Ok(Some(file))
}
