use crate::storage::maintenance::collection::backup::{
    changed, BackupAddress, BackupRestoreRecord, FileIdentity, FixedControlError, RootedDirectory,
};

pub(super) fn open(
    root: &RootedDirectory,
    canonical: &[u8; 64],
    record: BackupRestoreRecord,
) -> Result<RootedDirectory, FixedControlError> {
    checked_open(root, &canonical[..2], record.shard)
}

pub(super) fn source(
    shard: &RootedDirectory,
    name: &[u8],
    record: BackupRestoreRecord,
) -> Result<RootedDirectory, FixedControlError> {
    checked_open(shard, name, record.source)
}

pub(in super::super) fn destination(
    shard: &RootedDirectory,
    canonical: &[u8; 64],
    record: BackupRestoreRecord,
) -> Result<RootedDirectory, FixedControlError> {
    checked_open(shard, canonical, record.destination)
}

fn checked_open(
    parent: &RootedDirectory,
    name: &[u8],
    identity: FileIdentity,
) -> Result<RootedDirectory, FixedControlError> {
    let child = parent.open_directory_readonly(name)?;
    if child.identity() != identity {
        return Err(changed());
    }
    Ok(child)
}
pub(super) fn source_shard(
    root: &RootedDirectory,
    address: &BackupAddress,
    record: BackupRestoreRecord,
) -> Result<RootedDirectory, FixedControlError> {
    let shard = open(root, &address.canonical(), record)?;
    source(&shard, address.name(), record)?;
    Ok(shard)
}
