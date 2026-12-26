use crate::storage::maintenance::lifecycle::admission::{
    invalid, AdmissionError, Entry, FixedControlScratch, MutationGrant, Problem, RootedDirectory,
};

pub(super) fn require_only(
    entry: &Entry,
    allowed: Option<&[u8]>,
    scratch: &mut FixedControlScratch,
    names: &mut [u8; 4096],
    grant: &mut MutationGrant,
) -> Result<(), AdmissionError> {
    if let Some(stamp) = entry.stamp {
        grant.take_entry()?;
        let directory = RootedDirectory::open_fixed(&entry.path, stamp.identity(), false, scratch)?;
        if !directory.contains_only(allowed, names, grant)? {
            return Err(invalid(Problem::Busy));
        }
    }
    Ok(())
}
