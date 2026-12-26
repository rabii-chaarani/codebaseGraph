use std::fs::File;
use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::{read_coordination_incarnation, LockedFile};

use super::super::super::super::ReferenceEpochRecord;

pub(in crate::storage::maintenance::lifecycle::ownership::reference_epoch::root) fn use_incarnation(
    root: &Path,
    record: &ReferenceEpochRecord,
    held: Option<&LockedFile>,
) -> Result<Option<[u8; 32]>, NativeError> {
    if let Some(held) = held {
        if held.identity()? != record.use_lock || !held.is_current()? {
            return Ok(None);
        }
        held.coordination_incarnation()
    } else {
        read_coordination_incarnation(&File::open(root.join(".use.lock"))?)
    }
}
