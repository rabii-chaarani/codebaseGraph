use super::{Error, FixedFileStamp, MutationGrant, RootedDirectory};
use crate::storage::maintenance::lifecycle::ownership::legacy_coverage::names::NAMES;

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::advance) fn verify(
    root: &RootedDirectory,
    stamp: FixedFileStamp,
    grant: &mut MutationGrant,
) -> Result<bool, Error> {
    grant.take_entry()?;
    let file = root.open_readonly_file(NAMES[19])?;
    stamp.recheck(&file)?;
    Ok(true)
}
