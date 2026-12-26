use crate::storage::maintenance::collection::backup::{
    changed, BackupRestoreRecord, FixedControlError, FixedFileStamp, RootedDirectory,
};

use super::MARKER;
use crate::storage::locks::created_file_nonce;

mod bytes;
mod stamp;

pub(in crate::storage::maintenance::collection::backup) fn creator(
    directory: &RootedDirectory,
    record: BackupRestoreRecord,
    expected_wire: &[u8; 512],
) -> Result<FixedFileStamp, FixedControlError> {
    if created_file_nonce(&directory.pin_handle()?)? != Some(record.operation) {
        return Err(changed());
    }
    let file = directory.open_readonly_file(MARKER)?;
    let stamp = stamp::read(&file, record.operation)?;
    bytes::require(&file, expected_wire)?;
    stamp.recheck(&file)?;
    stamp.recheck(&directory.open_readonly_file(MARKER)?)?;
    Ok(stamp)
}
