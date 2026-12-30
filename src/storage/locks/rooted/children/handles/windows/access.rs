use super::RelativeOpen;
use windows_sys::{
    Wdk::Storage::FileSystem as ntfs,
    Win32::{
        Foundation::{GENERIC_READ, GENERIC_WRITE},
        Storage::FileSystem as winfs,
    },
};

pub(super) fn desired_access(options: RelativeOpen) -> u32 {
    (if options.directory {
        winfs::FILE_LIST_DIRECTORY
            | winfs::FILE_READ_ATTRIBUTES
            | winfs::FILE_READ_EA
            | if options.write {
                winfs::FILE_ADD_FILE
                    | winfs::FILE_ADD_SUBDIRECTORY
                    | winfs::FILE_WRITE_ATTRIBUTES
                    | winfs::FILE_WRITE_EA
            } else {
                0
            }
    } else if matches!(options.access, super::super::Access::Metadata) {
        winfs::FILE_READ_ATTRIBUTES
    } else {
        GENERIC_READ | if options.write { GENERIC_WRITE } else { 0 }
    }) | winfs::SYNCHRONIZE
        | if options.delete { winfs::DELETE } else { 0 }
}

pub(super) fn disposition(options: RelativeOpen) -> u32 {
    if options.create {
        ntfs::FILE_CREATE
    } else {
        ntfs::FILE_OPEN
    }
}

pub(super) fn create_options(options: RelativeOpen) -> u32 {
    let kind = if options.directory {
        ntfs::FILE_DIRECTORY_FILE
    } else {
        ntfs::FILE_NON_DIRECTORY_FILE
    };
    kind | ntfs::FILE_OPEN_REPARSE_POINT
        | ntfs::FILE_SYNCHRONOUS_IO_NONALERT
        | ntfs::FILE_WRITE_THROUGH
}
