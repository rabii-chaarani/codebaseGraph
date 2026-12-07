use crate::storage::maintenance::collection::backup::{
    changed, BackupAddress, FixedControlError, MutationGrant, RestoreControl, RootedDirectory,
};

use super::Source;
use crate::storage::maintenance::lifecycle::origin::ORIGIN_NAME;

mod receipt;

pub(super) fn source(
    shard: &RootedDirectory,
    address: &BackupAddress,
    control: &RestoreControl,
    retained: &mut Source<'_>,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let source = retained.source;
    if !source.contains_only(Some(ORIGIN_NAME), retained.scratch, grant)? {
        return Err(changed());
    }
    let expected = control.source_receipt.ok_or_else(changed)?;
    receipt::remove(source, retained.receipt, expected, grant)?;
    grant.check_time()?;
    shard.remove_empty_directory(address.name(), control.record.source)?;
    shard.sync_namespace().map_err(Into::into)
}
