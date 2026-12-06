use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::admission::AdmissionError;
use crate::storage::maintenance::lifecycle::generations::admission_fault::admission_invalid;
use crate::storage::maintenance::lifecycle::generations::names::NAMES;

pub(super) fn verify(
    directory: &RootedDirectory,
    receipts: [Option<FixedFileStamp>; 2],
    grant: &mut MutationGrant,
) -> Result<(), AdmissionError> {
    for (name, expected) in NAMES[12..].iter().zip(receipts) {
        if let Some(expected) = expected {
            grant.check_time()?;
            let file = directory.open_readonly_file(name)?;
            expected.recheck(&file)?;
        } else if directory.open_readonly_file(name).is_ok() {
            return Err(admission_invalid());
        }
    }
    Ok(())
}
