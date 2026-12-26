use crate::storage::maintenance::collection::backup::{
    creator, BackupRestoreRecord, FixedControlError, FixedFileStamp, MutationGrant,
    RootedDirectory, MARKER,
};

use crate::storage::locks::{set_created_file_nonce, write_fixed_range};

pub(super) fn publish(
    shard: &RootedDirectory,
    directory: &RootedDirectory,
    record: BackupRestoreRecord,
    wire: &[u8; 512],
    grant: &mut MutationGrant,
) -> Result<FixedFileStamp, FixedControlError> {
    set_created_file_nonce(&directory.pin_handle()?, &record.operation)?;
    let marker = directory.create_new(MARKER)?;
    set_created_file_nonce(&marker, &record.operation)?;
    write_fixed_range(&marker, 0, wire, grant)?;
    directory.sync_namespace()?;
    shard.sync_namespace()?;
    creator(directory, record, wire)
}
