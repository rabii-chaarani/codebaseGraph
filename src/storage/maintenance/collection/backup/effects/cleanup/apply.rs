use crate::storage::maintenance::collection::backup::{
    changed, BackupAddress, FixedControlError, MutationGrant, RestoreControl,
};

use super::super::shard;
use super::retained::Source;
use crate::storage::maintenance::lifecycle::admission::CanonicalMutation;

mod remove;

pub(super) fn remove(
    mutation: &CanonicalMutation<'_>,
    address: &BackupAddress,
    control: &RestoreControl,
    retained: &mut Source<'_>,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let record = control.record;
    let shard = shard::source_shard(mutation.directory(), address, record)?;
    let destination = shard::destination(&shard, &address.canonical(), record)?;
    if retained.source.identity() != record.source {
        return Err(changed());
    }
    retained
        .restored
        .recheck(&destination.open_readonly_file(b"partition.json")?)?;
    remove::source(&shard, address, control, retained, grant)
}
