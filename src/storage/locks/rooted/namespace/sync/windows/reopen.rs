use super::RootedDirectory;
use crate::storage::locks::{file_identity, rooted::anchor::native::native_io};
use std::fs::File;
use std::os::windows::io::{AsRawHandle, FromRawHandle};
use windows_sys::Win32::{Foundation::INVALID_HANDLE_VALUE, Storage::FileSystem as winfs};

impl RootedDirectory {
    pub(in crate::storage::locks::rooted) fn reopen_pinned_directory(
        &self,
        access: u32,
    ) -> std::io::Result<File> {
        let reopened = open_by_id(&self.directory, self.identity.fixed_words().1, access)?;
        if file_identity(&reopened).map_err(native_io)? != self.identity {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        Ok(reopened)
    }
}

fn open_by_id(directory: &File, inode: u64, access: u32) -> std::io::Result<File> {
    let id = winfs::FILE_ID_DESCRIPTOR {
        dwSize: std::mem::size_of::<winfs::FILE_ID_DESCRIPTOR>() as u32,
        Type: winfs::FileIdType,
        Anonymous: winfs::FILE_ID_DESCRIPTOR_0 {
            FileId: inode as i64,
        },
    };
    // SAFETY: the live pin prevents ID reuse; its own volume supplies
    // the hint. The descriptor is fixed-size and fully initialized.
    let handle = unsafe {
        winfs::OpenFileById(
            directory.as_raw_handle(),
            &id,
            access,
            winfs::FILE_SHARE_READ | winfs::FILE_SHARE_WRITE | winfs::FILE_SHARE_DELETE,
            std::ptr::null(),
            winfs::FILE_FLAG_BACKUP_SEMANTICS | winfs::FILE_FLAG_OPEN_REPARSE_POINT,
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        let error = std::io::Error::last_os_error();
        #[cfg(test)]
        eprintln!("namespace reopen failed: {error:?}");
        return Err(error);
    }
    // SAFETY: successful OpenFileById returned one owned handle.
    Ok(unsafe { File::from_raw_handle(handle) })
}
