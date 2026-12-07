use crate::storage::locks::{file_link_count, rooted::anchor::native::native_io};
use std::{fs::File, io};

pub(super) fn validate_kind(file: &File, directory: bool) -> io::Result<()> {
    let metadata = file.metadata()?;
    if (directory && !metadata.is_dir())
        || (!directory && (!metadata.is_file() || file_link_count(file).map_err(native_io)? != 1))
    {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if file.metadata()?.file_attributes()
            & windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT
            != 0
        {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
    }
    Ok(())
}
