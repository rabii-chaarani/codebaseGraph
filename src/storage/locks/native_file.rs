use super::fixed::FixedControlError;
use crate::storage::maintenance_budget::MutationGrant;
use std::fs::File;

#[cfg(windows)]
#[repr(align(8))]
struct NativeIoBytes<const N: usize>([u8; N]);

pub(crate) fn read_fixed_range(file: &File, offset: u64, bytes: &mut [u8]) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        file.read_exact_at(bytes, offset)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        let mut done = 0;
        while done < bytes.len() {
            let n = file.seek_read(
                &mut bytes[done..],
                offset
                    .checked_add(done as u64)
                    .ok_or(std::io::ErrorKind::InvalidInput)?,
            )?;
            if n == 0 {
                return Err(std::io::ErrorKind::UnexpectedEof.into());
            }
            done += n;
        }
        Ok(())
    }
    #[cfg(not(any(unix, windows)))]
    Err(std::io::ErrorKind::Unsupported.into())
}
pub(crate) fn write_fixed_range(
    file: &File,
    offset: u64,
    bytes: &[u8],
    grant: &MutationGrant,
) -> Result<(), FixedControlError> {
    let mut done = 0;
    while done < bytes.len() {
        grant.check_time()?;
        let at = offset
            .checked_add(done as u64)
            .ok_or(std::io::ErrorKind::InvalidInput)?;
        #[cfg(unix)]
        let n = {
            use std::os::unix::fs::FileExt;
            file.write_at(&bytes[done..], at)?
        };
        #[cfg(windows)]
        let n = {
            use std::os::windows::fs::FileExt;
            file.seek_write(&bytes[done..], at)?
        };
        #[cfg(not(any(unix, windows)))]
        return Err(std::io::ErrorKind::Unsupported.into());
        if n == 0 {
            return Err(std::io::ErrorKind::WriteZero.into());
        }
        done += n;
    }
    grant.check_time()?;
    file.sync_all()?;
    Ok(())
}

/// Creation-only physical file nonce. Metadata is outside primary CSV/JSON
/// bytes, survives chmod, and prevents numeric inode ABA from adopting a new
/// untagged file. Unsupported filesystems remain optional/untracked.
pub(crate) fn set_created_file_nonce(file: &File, nonce: &[u8; 32]) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        use std::os::fd::AsRawFd;
        let result = unsafe {
            libc::fsetxattr(
                file.as_raw_fd(),
                c"com.codebasegraph.origin".as_ptr(),
                nonce.as_ptr().cast(),
                nonce.len(),
                0,
                libc::XATTR_CREATE,
            )
        };
        if result != 0 {
            return Err(std::io::Error::last_os_error());
        }
        file.sync_all()?;
        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsRawFd;
        let result = unsafe {
            libc::fsetxattr(
                file.as_raw_fd(),
                c"user.codebasegraph.origin".as_ptr(),
                nonce.as_ptr().cast(),
                nonce.len(),
                libc::XATTR_CREATE,
            )
        };
        if result != 0 {
            return Err(std::io::Error::last_os_error());
        }
        file.sync_all()?;
        Ok(())
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::{
            Wdk::Storage::FileSystem::NtSetEaFile,
            Win32::{Foundation::RtlNtStatusToDosError, System::IO::IO_STATUS_BLOCK},
        };
        const NAME: &[u8] = b"CODEBASEGRAPH.ORIGIN";
        let mut aligned = NativeIoBytes([0u8; 64]);
        let bytes = &mut aligned.0;
        bytes[5] = NAME.len() as u8;
        bytes[6..8].copy_from_slice(&32u16.to_le_bytes());
        bytes[8..8 + NAME.len()].copy_from_slice(NAME);
        bytes[9 + NAME.len()..41 + NAME.len()].copy_from_slice(nonce);
        let mut io: IO_STATUS_BLOCK = unsafe { std::mem::zeroed() };
        let status = unsafe {
            NtSetEaFile(
                file.as_raw_handle(),
                &mut io,
                bytes.as_ptr().cast(),
                (41 + NAME.len()) as u32,
            )
        };
        if status < 0 {
            return Err(std::io::Error::from_raw_os_error(
                unsafe { RtlNtStatusToDosError(status) } as i32,
            ));
        }
        file.sync_all()?;
        Ok(())
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    Err(std::io::ErrorKind::Unsupported.into())
}
/// Replace only an existing, exactly matched creation nonce while the caller
/// retains its actual source/owner exclusion. This never creates a missing tag.
pub(crate) fn replace_created_file_nonce(
    file: &File,
    expected: &[u8; 32],
    next: &[u8; 32],
) -> std::io::Result<()> {
    if created_file_nonce(file)? != Some(*expected) {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    #[cfg(target_os = "macos")]
    {
        use std::os::fd::AsRawFd;
        let result = unsafe {
            libc::fsetxattr(
                file.as_raw_fd(),
                c"com.codebasegraph.origin".as_ptr(),
                next.as_ptr().cast(),
                next.len(),
                0,
                libc::XATTR_REPLACE,
            )
        };
        if result != 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsRawFd;
        let result = unsafe {
            libc::fsetxattr(
                file.as_raw_fd(),
                c"user.codebasegraph.origin".as_ptr(),
                next.as_ptr().cast(),
                next.len(),
                libc::XATTR_REPLACE,
            )
        };
        if result != 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    #[cfg(windows)]
    set_created_file_nonce(file, next)?;
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    return Err(std::io::ErrorKind::Unsupported.into());
    if created_file_nonce(file)? != Some(*next) {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    file.sync_all()
}
pub(crate) fn created_file_nonce(file: &File) -> std::io::Result<Option<[u8; 32]>> {
    let mut nonce = [0u8; 32];
    #[cfg(target_os = "macos")]
    {
        use std::os::fd::AsRawFd;
        let count = unsafe {
            libc::fgetxattr(
                file.as_raw_fd(),
                c"com.codebasegraph.origin".as_ptr(),
                nonce.as_mut_ptr().cast(),
                nonce.len(),
                0,
                0,
            )
        };
        if count < 0 {
            let error = std::io::Error::last_os_error();
            if matches!(error.raw_os_error(), Some(libc::ENOATTR | libc::ENOTSUP)) {
                return Ok(None);
            }
            return Err(error);
        }
        Ok((count == 32).then_some(nonce))
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsRawFd;
        let count = unsafe {
            libc::fgetxattr(
                file.as_raw_fd(),
                c"user.codebasegraph.origin".as_ptr(),
                nonce.as_mut_ptr().cast(),
                nonce.len(),
            )
        };
        if count < 0 {
            let error = std::io::Error::last_os_error();
            if matches!(error.raw_os_error(), Some(libc::ENODATA | libc::ENOTSUP)) {
                return Ok(None);
            }
            return Err(error);
        }
        Ok((count == 32).then_some(nonce))
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::{
            Wdk::Storage::FileSystem::NtQueryEaFile,
            Win32::{
                Foundation::{
                    RtlNtStatusToDosError, STATUS_EAS_NOT_SUPPORTED, STATUS_NONEXISTENT_EA_ENTRY,
                    STATUS_NO_EAS_ON_FILE,
                },
                System::IO::IO_STATUS_BLOCK,
            },
        };
        const NAME: &[u8] = b"CODEBASEGRAPH.ORIGIN";
        let mut aligned_query = NativeIoBytes([0u8; 32]);
        let query = &mut aligned_query.0;
        query[4] = NAME.len() as u8;
        query[5..5 + NAME.len()].copy_from_slice(NAME);
        let mut aligned_bytes = NativeIoBytes([0u8; 128]);
        let bytes = &mut aligned_bytes.0;
        let mut io: IO_STATUS_BLOCK = unsafe { std::mem::zeroed() };
        let status = unsafe {
            NtQueryEaFile(
                file.as_raw_handle(),
                &mut io,
                bytes.as_mut_ptr().cast(),
                bytes.len() as u32,
                true,
                query.as_ptr().cast(),
                (6 + NAME.len()) as u32,
                std::ptr::null(),
                true,
            )
        };
        if [
            STATUS_NO_EAS_ON_FILE,
            STATUS_NONEXISTENT_EA_ENTRY,
            STATUS_EAS_NOT_SUPPORTED,
        ]
        .contains(&status)
        {
            return Ok(None);
        }
        if status < 0 {
            return Err(std::io::Error::from_raw_os_error(
                unsafe { RtlNtStatusToDosError(status) } as i32,
            ));
        }
        let name_len = bytes[5] as usize;
        let value_len = u16::from_le_bytes(bytes[6..8].try_into().unwrap()) as usize;
        if io.Information < 8 + name_len + 1 + value_len
            || name_len != NAME.len()
            || value_len != 32
            || bytes[8..8 + name_len] != *NAME
        {
            return Ok(None);
        }
        nonce.copy_from_slice(&bytes[9 + name_len..41 + name_len]);
        Ok(Some(nonce))
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    Ok(None)
}
