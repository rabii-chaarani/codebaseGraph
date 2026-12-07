use crate::storage::maintenance::collection::backup::{
    changed, File, FixedControlError, FixedControlKind, FixedFileStamp,
};

use super::created_file_nonce;

pub(super) fn read(file: &File, operation: [u8; 32]) -> Result<FixedFileStamp, FixedControlError> {
    let stamp = FixedFileStamp::capture(file, FixedControlKind::File)?;
    if stamp.len() != 512 || created_file_nonce(file)? != Some(operation) {
        return Err(changed());
    }
    Ok(stamp)
}
