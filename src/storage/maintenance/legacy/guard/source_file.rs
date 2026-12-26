use std::fs::File;
use {
    crate::storage::locks::FileIdentity, crate::storage::locks::FixedControlError,
    crate::storage::locks::FixedControlKind, crate::storage::locks::FixedFileStamp,
};

pub(super) fn stamp(file: &File) -> Result<FixedFileStamp, FixedControlError> {
    FixedFileStamp::capture(file, FixedControlKind::File)
}

pub(super) fn identity(file: &File) -> Result<FileIdentity, FixedControlError> {
    stamp(file).map(|stamp| stamp.identity())
}

pub(super) fn matches<const N: usize>(
    files: [&File; N],
    expected: [FileIdentity; N],
) -> Result<bool, FixedControlError> {
    for (file, expected) in files.into_iter().zip(expected) {
        if identity(file)? != expected {
            return Ok(false);
        }
    }
    Ok(true)
}
