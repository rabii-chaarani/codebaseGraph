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
    let canonical = address.canonical();
    let shard = shard::open(mutation.directory(), &canonical, record)?;
    shard::source(&shard, address.name(), record)?;
    let destination = shard::destination(&shard, &canonical, record)?;
    if retained.source.identity() != record.source {
        return Err(changed());
    }
    retained
        .restored
        .recheck(&destination.open_readonly_file(b"partition.json")?)?;
    remove::source(&shard, address, control, retained, grant)
}
