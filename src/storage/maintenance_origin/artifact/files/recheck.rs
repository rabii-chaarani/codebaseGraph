use super::super::super::super::locks::FixedFileStamp;
use crate::error::NativeError;
use std::fs::File;

pub(in crate::storage::maintenance_origin::artifact) fn recheck(
    s: FixedFileStamp,
    file: &File,
) -> Result<(), NativeError> {
    s.recheck(file)
        .map_err(|_| NativeError::InvalidInput("artifact_origin_source_changed".into()))
}
