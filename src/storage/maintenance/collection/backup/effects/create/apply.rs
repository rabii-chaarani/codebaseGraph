use crate::storage::maintenance::collection::backup::{
    BackupAddress, BackupRestoreRecord, CreatedDestination, FixedControlError, MutationGrant,
};

use super::super::shard;
use crate::storage::maintenance::lifecycle::admission::CanonicalMutation;

mod marker;

pub(super) fn create(
    mutation: &CanonicalMutation<'_>,
    address: &BackupAddress,
    record: BackupRestoreRecord,
    marker_wire: &[u8; 512],
    grant: &mut MutationGrant,
) -> Result<CreatedDestination, FixedControlError> {
    let canonical = address.canonical();
    let shard = shard::open(mutation.directory(), &canonical, record)?;
    let source = shard::source(&shard, address.name(), record)?;
    record
        .payload
        .recheck(&source.open_readonly_file(b"partition.json")?)?;
    grant.check_time()?;
    let directory = shard.create_directory(&canonical)?;
    let stamp = marker::publish(&shard, &directory, record, marker_wire, grant)?;
    #[cfg(all(test, debug_assertions))]
    crate::storage::maintenance::collection::backup::fault::cut(
        record.root,
        crate::storage::maintenance::collection::backup::BackupFault::AfterCreatorSync,
    );
    Ok(CreatedDestination {
        directory: directory.identity(),
        epoch: mutation.epoch().after,
        marker: stamp,
    })
}
