use crate::storage::maintenance::collection::backup::{
    changed, verify_digest, BackupRestoreRecord, File, FixedControlError, FixedControlKind,
    FixedFileStamp, RootedDirectory,
};

use crate::storage::locks::file_identity;

pub(in super::super) fn payload(
    destination: &RootedDirectory,
    record: BackupRestoreRecord,
    cancel: &dyn Fn() -> bool,
) -> Result<File, FixedControlError> {
    let payload = destination.open_readonly_file(b"partition.json")?;
    if file_identity(&payload).map_err(|_| changed())? != record.payload.identity() {
        return Err(changed());
    }
    verify_digest(&payload, record.payload.len(), record.digest, cancel)?;
    Ok(payload)
}

pub(in super::super) fn stamp(
    destination: &RootedDirectory,
    record: BackupRestoreRecord,
    cancel: &dyn Fn() -> bool,
) -> Result<(File, FixedFileStamp), FixedControlError> {
    let file = payload(destination, record, cancel)?;
    let stamp = FixedFileStamp::capture(&file, FixedControlKind::File)?;
    Ok((file, stamp))
}
