use crate::error::NativeError;
use std::fs::File;
use {crate::storage::locks::FixedControlKind, crate::storage::locks::FixedFileStamp};

pub(in crate::storage::maintenance::lifecycle::origin::artifact) fn stamp(
    file: &File,
) -> Result<FixedFileStamp, NativeError> {
    FixedFileStamp::capture(file, FixedControlKind::File)
        .map_err(|_| NativeError::InvalidInput("artifact_origin_file_changed_or_aliased".into()))
}
