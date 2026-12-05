use crate::storage::locks::{
    FileIdentity, FixedControlError, FixedControlKind, FixedControlProblem, FixedFileStamp,
};
use windows_sys::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT,
    FILE_BASIC_INFO,
};

pub(super) fn decode_stamp(
    info: BY_HANDLE_FILE_INFORMATION,
    basic: FILE_BASIC_INFO,
) -> Result<FixedFileStamp, FixedControlError> {
    if info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(FixedControlError::Invalid(FixedControlProblem::Aliased));
    }
    Ok(FixedFileStamp {
        identity: FileIdentity::from_fixed_words(
            u64::from(info.dwVolumeSerialNumber),
            (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
        ),
        kind: if info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
            FixedControlKind::Directory
        } else {
            FixedControlKind::File
        },
        len: (u64::from(info.nFileSizeHigh) << 32) | u64::from(info.nFileSizeLow),
        links: u64::from(info.nNumberOfLinks),
        modified: [basic.LastWriteTime, 0],
        changed: [basic.ChangeTime, 0],
    })
}
