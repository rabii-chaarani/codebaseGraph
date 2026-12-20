use crate::storage::maintenance::collection::backup::{
    changed, BackupRestoreRecord, FixedControlError, RootedDirectory,
};

pub(super) fn open(
    root: &RootedDirectory,
    canonical: &[u8; 64],
    record: BackupRestoreRecord,
) -> Result<RootedDirectory, FixedControlError> {
    let shard = root.open_directory_readonly(&canonical[..2])?;
    if shard.identity() != record.shard {
        return Err(changed());
    }
    Ok(shard)
}

pub(super) fn source(
    shard: &RootedDirectory,
    name: &[u8],
    record: BackupRestoreRecord,
) -> Result<RootedDirectory, FixedControlError> {
    let source = shard.open_directory_readonly(name)?;
    if source.identity() != record.source {
        return Err(changed());
    }
    Ok(source)
}

pub(in super::super) fn destination(
    shard: &RootedDirectory,
    canonical: &[u8; 64],
    record: BackupRestoreRecord,
) -> Result<RootedDirectory, FixedControlError> {
    let destination = shard.open_directory_readonly(canonical)?;
    if destination.identity() != record.destination {
        return Err(changed());
    }
    Ok(destination)
}
