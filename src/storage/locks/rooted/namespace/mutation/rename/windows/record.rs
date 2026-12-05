mod init;
mod view;

use windows_sys::{Wdk::Storage::FileSystem::FILE_RENAME_INFORMATION, Win32::Foundation::HANDLE};

#[repr(C)]
pub(super) struct Rename {
    flags: u32,
    root: HANDLE,
    length: u32,
    name: [u16; 256],
}
const _: () = assert!(
    std::mem::offset_of!(Rename, name) == std::mem::offset_of!(FILE_RENAME_INFORMATION, FileName)
);
