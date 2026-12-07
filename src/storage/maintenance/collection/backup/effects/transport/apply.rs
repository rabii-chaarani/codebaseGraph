use crate::storage::maintenance::collection::backup::{
    creator, BackupAddress, FixedControlError, MutationGrant, RestoreControl,
};

use super::super::shard;
use super::source::Held;
use crate::storage::maintenance::lifecycle::admission::CanonicalMutation;

mod publish;

pub(super) fn move_payload(
    mutation: &CanonicalMutation<'_>,
    address: &BackupAddress,
    control: &RestoreControl,
    held: &Held<'_>,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    held.require_pair(control)?;
    let record = control.record;
    let canonical = address.canonical();
    let shard = shard::open(mutation.directory(), &canonical, record)?;
    shard::source(&shard, address.name(), record)?;
    held.require_directory(record)?;
    let destination = shard::destination(&shard, &canonical, record)?;
    creator(&destination, record, held.marker_wire)?;
    held.require_payload(record)?;
    publish::rename(held.source, &shard, &destination, record, grant)
}
