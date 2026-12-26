use crate::error::NativeError;
use crate::storage::locks::FixedFileStamp;
use std::fs::File;

pub(in crate::storage::maintenance::lifecycle::origin::artifact) fn recheck(
    s: FixedFileStamp,
    file: &File,
) -> Result<(), NativeError> {
    s.recheck(file)
        .map_err(|_| NativeError::InvalidInput("artifact_origin_source_changed".into()))
}
