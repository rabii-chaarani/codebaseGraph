use crate::storage::maintenance::lifecycle::admission::{
    AdmissionError, Entry, FixedControlScratch, FixedLockedFile, MutationGrant,
};

pub(super) fn acquire(
    entries: &[Option<Entry>; 10],
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
) -> Result<[Option<FixedLockedFile>; 10], AdmissionError> {
    let mut held = std::array::from_fn(|_| None);
    for (index, entry) in entries.iter().enumerate() {
        if let Some(entry) = entry {
            held[index] = Some(entry.lock(scratch, grant)?);
        }
    }
    Ok(held)
}
