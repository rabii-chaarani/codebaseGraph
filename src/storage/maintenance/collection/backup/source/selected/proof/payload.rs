use super::{BackupIssue, RootedDirectory, SourceBinding};
use crate::storage::maintenance::collection::backup::{FixedControlKind, FixedFileStamp};
use std::fs::File;

mod digest;

pub(in super::super) struct VerifiedPayload {
    pub(in super::super) file: File,
    pub(in super::super) stamp: FixedFileStamp,
    pub(in super::super) digest: [u8; 32],
}

pub(super) fn verify(
    source: &RootedDirectory,
    binding: &SourceBinding<'_>,
) -> Result<VerifiedPayload, BackupIssue> {
    let mut file = source.open_readonly_file(b"partition.json")?;
    let stamp =
        FixedFileStamp::capture(&file, FixedControlKind::File).map_err(|_| BackupIssue::Changed)?;
    if binding.source.association.selected_backup_loader_usable() != Some(true)
        || !binding.source.association.selected_backup_matches(
            binding.source.address.key(),
            source.identity(),
            stamp,
        )
    {
        return Err(BackupIssue::Unknown);
    }
    // Only one cache descriptor is ever held alongside the source pair.
    let digest = digest::of(&mut file, binding.cancel)?;
    stamp.recheck(&file).map_err(|_| BackupIssue::Changed)?;
    drop(file);
    let file = source.open_readonly_file(b"partition.json")?;
    stamp.recheck(&file).map_err(|_| BackupIssue::Changed)?;
    Ok(VerifiedPayload {
        file,
        stamp,
        digest,
    })
}
