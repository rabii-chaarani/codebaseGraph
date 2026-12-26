use std::fs::File;

use crate::error::NativeError;
use crate::storage::locks::FixedFileStamp;

pub(crate) fn recheck(before: FixedFileStamp, file: &File) -> Result<(), NativeError> {
    before
        .recheck(file)
        .map_err(|_| NativeError::InvalidInput("generation_source_changed".into()))
}
