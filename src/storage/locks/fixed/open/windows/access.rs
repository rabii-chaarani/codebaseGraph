use super::FixedControlKind;
use windows_sys::Win32::{
    Foundation::{GENERIC_READ, GENERIC_WRITE},
    Storage::FileSystem::FILE_READ_ATTRIBUTES,
};

pub(super) fn required_access(kind: FixedControlKind, write: bool) -> u32 {
    if kind == FixedControlKind::Directory {
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_ADD_FILE, FILE_ADD_SUBDIRECTORY, FILE_LIST_DIRECTORY, FILE_WRITE_ATTRIBUTES,
            SYNCHRONIZE,
        };
        FILE_READ_ATTRIBUTES
            | FILE_LIST_DIRECTORY
            | SYNCHRONIZE
            | if write {
                FILE_ADD_FILE | FILE_ADD_SUBDIRECTORY | FILE_WRITE_ATTRIBUTES
            } else {
                0
            }
    } else {
        GENERIC_READ | if write { GENERIC_WRITE } else { 0 }
    }
}
