use std::fs::File;

use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::admission::AdmissionError;

use super::super::exclusion::LockedGeneration;

pub(super) fn verify(
    site: &LockedGeneration,
    name: &[u8],
    stamp: FixedFileStamp,
    detached: Option<&[u8; 73]>,
    grant: &mut MutationGrant,
) -> Result<File, AdmissionError> {
    grant.check_time()?;
    let file = if let Some(name) = detached {
        site.root.open_readonly_file(name)?
    } else {
        site.directory.open_readonly_file(name)?
    };
    stamp.recheck(&file)?;
    Ok(file)
}
