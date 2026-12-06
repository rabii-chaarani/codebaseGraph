use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use crate::error::NativeError;
use crate::storage::atomic::sync_dir;

use super::super::super::super::{ReferenceEpochRecord, REFERENCE_EPOCH_FILE};
use super::super::super::encode_reference_epoch;

pub(super) fn persist(root: &Path, record: &ReferenceEpochRecord) -> Result<(), NativeError> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join(REFERENCE_EPOCH_FILE))?;
    file.write_all(&encode_reference_epoch(record)?)?;
    file.sync_all()?;
    sync_dir(root)?;
    Ok(())
}
