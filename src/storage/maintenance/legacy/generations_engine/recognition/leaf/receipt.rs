use super::{invalid, FixedControlError, FixedFileStamp, Job};
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::legacy::read::read_legacy_final;

pub(super) fn verify(job: &Job, stamp: FixedFileStamp) -> Result<(), FixedControlError> {
    let version = job.owner.as_ref().unwrap().closed_version();
    let directory = RootedDirectory::open_readonly_root(&job.member, version.member_identity())?;
    let (_, _, actual) =
        read_legacy_final(&directory, version.root_identity()).map_err(|_| invalid())?;
    if actual != stamp {
        return Err(invalid());
    }
    Ok(())
}
