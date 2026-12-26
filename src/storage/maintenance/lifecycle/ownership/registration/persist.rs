use std::fs;
use std::path::Path;

use crate::error::NativeError;
use crate::storage::atomic::write_json_atomically;

use super::super::{invalid, reject_file_alias};
use super::PairRegistration;

pub(super) fn register(path: &Path, record: &PairRegistration) -> Result<(), NativeError> {
    if !path.exists() {
        return write_json_atomically(path, record);
    }
    reject_file_alias(path)?;
    let existing: PairRegistration = serde_json::from_slice(&fs::read(path)?)?;
    if existing.database != record.database || existing.manifest != record.manifest {
        return Err(invalid("direct_registration_conflict"));
    }
    Ok(())
}
