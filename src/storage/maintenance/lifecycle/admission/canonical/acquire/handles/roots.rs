use crate::storage::maintenance::lifecycle::admission::{
    invalid, AdmissionError, Entry, FixedControlScratch, MutationGrant, Problem, RootedDirectory,
};

pub(super) fn open(
    root: &Entry,
    destination: &Entry,
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
) -> Result<(RootedDirectory, RootedDirectory), AdmissionError> {
    let identity = root
        .stamp
        .ok_or_else(|| invalid(Problem::InvalidRecord))?
        .identity();
    grant.take_entry()?;
    let rooted = RootedDirectory::open_fixed(&root.path, identity, true, scratch)?;
    grant.take_entry()?;
    let destination = RootedDirectory::open_fixed(
        &destination.path,
        destination.stamp.unwrap().identity(),
        true,
        scratch,
    )?;
    Ok((rooted, destination))
}
