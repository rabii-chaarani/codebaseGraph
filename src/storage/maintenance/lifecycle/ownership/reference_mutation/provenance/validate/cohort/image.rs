use std::fs::File;
use std::io::Read;

use crate::error::NativeError;
use crate::storage::locks::{FixedControlKind, FixedFileStamp};

use super::super::super::super::super::invalid;
use super::ArtifactCohortRecord;

pub(super) fn read(mut file: &File) -> Result<Option<(ArtifactCohortRecord, u64)>, NativeError> {
    let stamp = FixedFileStamp::capture(file, FixedControlKind::File)
        .map_err(|_| invalid("artifact_producer_cohort_changed"))?;
    let length = file.metadata()?.len();
    if length > 1024 {
        return Ok(None);
    }
    let mut bytes = [0; 1024];
    file.read_exact(&mut bytes[..length as usize])?;
    let Ok(record) = serde_json::from_slice(&bytes[..length as usize]) else {
        return Ok(None);
    };
    stamp
        .recheck(file)
        .map_err(|_| invalid("artifact_producer_cohort_changed"))?;
    Ok(Some((record, length)))
}
