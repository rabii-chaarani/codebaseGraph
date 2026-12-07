use crate::storage::maintenance::collection::backup::{
    changed, creator, marker_wire, BackupRestoreRecord, FixedControlError, RootedDirectory,
};

mod verify;

pub(super) use verify::{payload, stamp};

pub(super) fn open(
    shard: &RootedDirectory,
    canonical: &[u8; 64],
    record: BackupRestoreRecord,
) -> Result<RootedDirectory, FixedControlError> {
    let destination = shard.open_directory_readonly(canonical)?;
    if destination.identity() != record.destination {
        return Err(changed());
    }
    creator(&destination, record, &marker_wire(record))?;
    Ok(destination)
}
