use std::fs::File;

use crate::error::NativeError;
use crate::storage::locks::{FixedControlKind, FixedFileStamp};

pub(crate) fn stamp(file: &File) -> Result<FixedFileStamp, NativeError> {
    FixedFileStamp::capture(file, FixedControlKind::File)
        .map_err(|_| NativeError::InvalidInput("generation_source_changed_or_aliased".into()))
}
