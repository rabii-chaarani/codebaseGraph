use super::{FixedControlError, FixedFileStamp};
use std::fs::File;
use {
    crate::storage::locks::read_fixed_range,
    crate::storage::maintenance::lifecycle::ownership::automatic_direct::errors::changed,
    crate::storage::maintenance::lifecycle::ownership::ArtifactCohortRecord,
};

pub(super) fn read_record(
    file: &File,
    stamp: &FixedFileStamp,
) -> Result<ArtifactCohortRecord, FixedControlError> {
    if stamp.len() > 1024 {
        return Err(changed());
    }
    let mut body = [0; 1024];
    let bytes = &mut body[..stamp.len() as usize];
    read_fixed_range(file, 0, bytes)?;
    serde_json::from_slice(bytes).map_err(|_| changed())
}
