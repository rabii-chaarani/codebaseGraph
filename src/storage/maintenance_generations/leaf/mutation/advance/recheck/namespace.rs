use std::fs::File;

use crate::storage::locks::{FileIdentity, FixedFileStamp, RootedDirectory};
use crate::storage::maintenance_admission::AdmissionError;
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_generation_gate::files::generation::open_generation;
use crate::storage::maintenance_generations::admission_fault::admission_invalid;

pub(super) fn verify(
    root: &RootedDirectory,
    directory: FileIdentity,
    generation: (&[u8; 128], u8),
    current: FixedFileStamp,
    grant: &mut MutationGrant,
) -> Result<File, AdmissionError> {
    grant.check_time()?;
    let opened =
        open_generation(root, generation.0, generation.1).map_err(|_| admission_invalid())?;
    if opened.identity() != directory {
        return Err(admission_invalid());
    }
    drop(opened);
    grant.check_time()?;
    let file = root.open_readonly_file(b"active.json")?;
    current.recheck(&file)?;
    Ok(file)
}
