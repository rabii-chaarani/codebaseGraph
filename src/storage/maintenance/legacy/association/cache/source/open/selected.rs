use super::{BackupCache, LegacyIssue, RootedDirectory};
use std::io;

pub(super) fn open(
    prefix: &RootedDirectory,
    canonical: &[u8; 64],
    backup: BackupCache,
) -> Result<RootedDirectory, LegacyIssue> {
    match prefix.open_directory_readonly(canonical) {
        Ok(_) => return Err(LegacyIssue::Changed),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    let directory = prefix.open_directory_readonly(&backup.name[..usize::from(backup.len)])?;
    if directory.identity() != backup.directory {
        return Err(LegacyIssue::Changed);
    }
    Ok(directory)
}
