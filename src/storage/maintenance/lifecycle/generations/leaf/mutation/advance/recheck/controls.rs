use crate::storage::locks::file_identity;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::admission::AdmissionError;
use crate::storage::maintenance::lifecycle::generation_gate::names::resource::resource_name;
use crate::storage::maintenance::lifecycle::generations::admission_fault::admission_invalid;

use super::super::exclusion::{controls::names, LockedGeneration};

pub(super) fn verify(
    site: &LockedGeneration,
    grant: &mut MutationGrant,
) -> Result<(), AdmissionError> {
    for (name, held) in names(&resource_name()).into_iter().zip(&site.held) {
        grant.check_time()?;
        let file = site.directory.open_readonly_file(name)?;
        if file_identity(&file).map_err(|_| admission_invalid())?
            != file_identity(held.file()).map_err(|_| admission_invalid())?
        {
            return Err(admission_invalid());
        }
    }
    Ok(())
}
