use crate::storage::maintenance::collection::backup::{
    creator, effects, marker_wire, BackupRestoreRecord, FixedControlError, RootedDirectory,
};

mod verify;

pub(super) use verify::{payload, stamp};

pub(super) fn open(
    shard: &RootedDirectory,
    canonical: &[u8; 64],
    record: BackupRestoreRecord,
) -> Result<RootedDirectory, FixedControlError> {
    let destination = effects::destination(shard, canonical, record)?;
    creator(&destination, record, &marker_wire(record))?;
    Ok(destination)
}
