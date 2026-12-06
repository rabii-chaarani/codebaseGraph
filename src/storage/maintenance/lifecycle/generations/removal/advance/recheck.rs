use crate::storage::locks::FixedControlScratch;
use crate::storage::locks::{FileIdentity, FixedFileStamp};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::closed::ClosedReceipts;
use crate::storage::maintenance::lifecycle::generations::admission_fault::admission_invalid;
use {
    crate::storage::maintenance::lifecycle::admission::AdmissionError,
    crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding,
};

use super::super::directory;
use super::exclusion::Site;

fn verify(
    site: &Site,
    current: FixedFileStamp,
    generation: (&[u8; 128], u8),
    directory_id: FileIdentity,
    grant: &mut MutationGrant,
) -> Result<(), AdmissionError> {
    grant.check_time()?;
    current.recheck(&site.root.open_readonly_file(b"active.json")?)?;
    let now = directory::open(&site.root, generation, directory_id)?;
    if now.is_some() != site.directory.is_some() {
        return Err(admission_invalid());
    }
    Ok(())
}

pub(super) fn bind<'a>(
    site: &'a Site,
    records: &'a ClosedReceipts,
    current: FixedFileStamp,
    binding: &'a mut PreparedTargetBinding,
) -> impl FnMut(&mut FixedControlScratch, &mut MutationGrant) -> Result<(), AdmissionError> + 'a {
    move |_, grant| {
        binding.recheck(grant)?;
        let origin = &records.origin;
        verify(
            site,
            current,
            (&origin.generation, origin.generation_len),
            origin.directory,
            grant,
        )
    }
}
