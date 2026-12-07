use crate::storage::maintenance::collection::backup::{
    changed, FixedControlError, PreparedBackup, RestoreControl, RetainedAssociationPrefix,
};

use crate::storage::maintenance::{CursorAddress, MaintenanceCursor, WorkCategory};

mod record;

pub(super) fn create(
    backup: &PreparedBackup,
    mut cursor: MaintenanceCursor,
    prefix: Option<RetainedAssociationPrefix>,
    epoch: u64,
) -> Result<RestoreControl, FixedControlError> {
    let mut name = [0; 128];
    let address = backup.plan.address.name();
    name.get_mut(..address.len())
        .ok_or_else(changed)?
        .copy_from_slice(address);
    cursor.inspected(WorkCategory::TemporaryOrBackup, CursorAddress(name));
    let cursor = cursor.encode();
    let operation = record::nonce()?;
    Ok(RestoreControl {
        cursor,
        record: record::planned(&backup.plan, epoch, operation, name),
        database: backup.association.database_stamp(),
        manifest: backup.association.manifest_stamp(),
        association: backup.association.cache_certificate(),
        epoch,
        source_receipt: None,
        prefix,
    })
}
