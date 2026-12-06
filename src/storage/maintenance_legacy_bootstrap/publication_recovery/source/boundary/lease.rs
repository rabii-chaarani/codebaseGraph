use super::{Captured, Location, Paths};
use crate::storage::locks::{FileIdentity, FixedControlError, FixedLockedFile, RootedDirectory};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_bootstrap::{checked_entry, publication_recovery::gate};

pub(super) fn open(
    location: &Location,
    paths: &Paths,
    captured: &mut Captured,
    root: FileIdentity,
    grant: &mut MutationGrant,
) -> Result<(RootedDirectory, FixedLockedFile, FixedLockedFile), FixedControlError> {
    let scratch = &mut captured.scratch;
    let root = RootedDirectory::open_fixed(&location.root, root, true, scratch)?;
    let writer = gate::lock(checked_entry(
        &location.writer,
        captured.entries[6],
        scratch,
        grant,
    )?)?;
    let gate = gate::open(&paths.controls[0], scratch)?;
    Ok((root, writer, gate))
}
