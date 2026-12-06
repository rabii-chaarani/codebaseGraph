use super::{BackupIssue, RootedDirectory};
use crate::storage::maintenance::collection::backup::BackupAddress;
use std::io;

pub(in super::super) struct Directories {
    pub(in super::super) shard: RootedDirectory,
    pub(in super::super) source: RootedDirectory,
}

pub(super) fn open(
    root: &RootedDirectory,
    address: &BackupAddress,
) -> Result<Directories, BackupIssue> {
    let canonical = address.canonical();
    let shard = root.open_directory_readonly(&canonical[..2])?;
    match shard.open_directory_readonly(&canonical) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Ok(_) => return Err(BackupIssue::Unknown),
        Err(error) => return Err(error.into()),
    }
    let source = shard.open_directory_readonly(address.name())?;
    Ok(Directories { shard, source })
}

pub(super) fn require_current(
    cache: &Directories,
    address: &BackupAddress,
) -> Result<(), BackupIssue> {
    if cache
        .shard
        .open_directory_readonly(address.name())?
        .identity()
        != cache.source.identity()
    {
        return Err(BackupIssue::Changed);
    }
    Ok(())
}
