use crate::storage::maintenance::lifecycle::admission::{
    AdmissionError, FixedLockedFile, MutationGrant, PreparedCanonical, RootedDirectory,
};

mod authority;
mod lock;
mod roots;

pub(super) struct Held {
    _destination: RootedDirectory,
    directory: RootedDirectory,
    locks: [Option<FixedLockedFile>; 10],
    selector: usize,
}
pub(super) fn acquire(
    prepared: &mut PreparedCanonical,
    grant: &mut MutationGrant,
) -> Result<Held, AdmissionError> {
    let locks = lock::acquire(&prepared.locks, &mut prepared.scratch, grant)?;
    let (directory, destination) = roots::open(
        &prepared.root,
        &prepared.destination,
        &mut prepared.scratch,
        grant,
    )?;
    Ok(Held {
        locks,
        directory,
        _destination: destination,
        selector: prepared.selector_index,
    })
}
