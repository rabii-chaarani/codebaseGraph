use crate::error::NativeError;
#[cfg(windows)]
use std::fs::OpenOptions;
use std::fs::{self, File};
use std::path::Path;

/// Exact OS error compatibility for the declared Rust1.82 minimum.
pub(crate) fn is_directory_not_empty(error: &std::io::Error) -> bool {
    #[cfg(unix)]
    {
        error.raw_os_error() == Some(libc::ENOTEMPTY)
    }
    #[cfg(windows)]
    {
        error.raw_os_error() == Some(145)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = error;
        false
    }
}
pub(crate) fn directory_not_empty_error() -> std::io::Error {
    #[cfg(unix)]
    {
        std::io::Error::from_raw_os_error(libc::ENOTEMPTY)
    }
    #[cfg(windows)]
    {
        std::io::Error::from_raw_os_error(145)
    }
    #[cfg(not(any(unix, windows)))]
    {
        std::io::Error::new(std::io::ErrorKind::Other, "directory not empty")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct FileIdentity {
    volume: u64,
    index: u64,
}
impl FileIdentity {
    /// Fixed persistence facts only; these words confer no ownership.
    pub(crate) fn fixed_words(self) -> (u64, u64) {
        (self.volume, self.index)
    }
    pub(crate) fn from_fixed_words(volume: u64, index: u64) -> Self {
        Self { volume, index }
    }
}

pub(crate) fn path_identity(path: &Path) -> Result<FileIdentity, NativeError> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() {
        return Err(NativeError::InvalidInput(format!(
            "symlink_identity: {}",
            path.display()
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Ok(FileIdentity {
            volume: metadata.dev(),
            index: metadata.ino(),
        })
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS;
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)?;
        file_identity(&file)
    }
    #[cfg(not(any(unix, windows)))]
    Err(NativeError::InvalidInput(
        "physical_identity_unavailable".into(),
    ))
}

pub(crate) fn file_identity(file: &File) -> Result<FileIdentity, NativeError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let metadata = file.metadata()?;
        Ok(FileIdentity {
            volume: metadata.dev(),
            index: metadata.ino(),
        })
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Storage::FileSystem::{
            GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
        };
        let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok(FileIdentity {
            volume: u64::from(info.dwVolumeSerialNumber),
            index: (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
        })
    }
    #[cfg(not(any(unix, windows)))]
    Err(NativeError::InvalidInput(
        "physical_identity_unavailable".into(),
    ))
}

pub(crate) fn file_link_count(file: &File) -> Result<u64, NativeError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Ok(file.metadata()?.nlink())
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Storage::FileSystem::{
            GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
        };
        let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok(u64::from(info.nNumberOfLinks))
    }
    #[cfg(not(any(unix, windows)))]
    Err(NativeError::InvalidInput(
        "physical_link_count_unavailable".into(),
    ))
}

pub(super) fn regular_unaliased(path: &Path) -> Result<bool, NativeError> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Ok(false);
    }
    let file = File::open(path)?;
    Ok(file_identity(&file)? == path_identity(path)? && file_link_count(&file)? == 1)
}
