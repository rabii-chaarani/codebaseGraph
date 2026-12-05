use super::super::super::super::locks::{FixedControlKind, FixedFileStamp};
use crate::error::NativeError;
use std::fs::File;

pub(in crate::storage::maintenance_origin::artifact) fn stamp(
    file: &File,
) -> Result<FixedFileStamp, NativeError> {
    FixedFileStamp::capture(file, FixedControlKind::File)
        .map_err(|_| NativeError::InvalidInput("artifact_origin_file_changed_or_aliased".into()))
}
