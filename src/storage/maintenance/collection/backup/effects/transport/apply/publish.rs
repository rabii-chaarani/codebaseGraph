use crate::storage::maintenance::collection::backup::{
    changed, BackupRestoreRecord, FixedControlError, MutationGrant, RootedDirectory,
};

use crate::storage::locks::{file_identity, FixedControlKind};

pub(super) fn rename(
    source: &RootedDirectory,
    shard: &RootedDirectory,
    destination: &RootedDirectory,
    record: BackupRestoreRecord,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    grant.check_time()?;
    let name = b"partition.json";
    let identity = record.payload.identity();
    source.rename_no_replace(name, destination, name, identity, FixedControlKind::File)?;
    let restored = destination.open_readonly_file(name)?;
    if file_identity(&restored).map_err(|_| changed())? != identity {
        return Err(changed());
    }
    destination.sync_namespace()?;
    source.sync_namespace()?;
    shard.sync_namespace()?;
    #[cfg(all(test, debug_assertions))]
    crate::storage::maintenance::collection::backup::fault::cut(
        record.root,
        crate::storage::maintenance::collection::backup::BackupFault::AfterPayloadRestore,
    );
    Ok(())
}
