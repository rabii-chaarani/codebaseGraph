#[cfg(target_os = "macos")]
use super::native_io;
use super::RootedDirectory;
#[cfg(target_os = "macos")]
use crate::storage::locks::file_identity;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::MutationGrant;
#[cfg(target_os = "macos")]
use std::fs::File;

/// Fixed-buffer native directory streaming. Names are borrowed only for the
/// callback; there is no retained union/catalog, libc DIR or child-path join.
impl RootedDirectory {
    pub(crate) fn visit_entries(
        &self,
        bytes: &mut [u8; 4096],
        visit: &mut impl FnMut(&[u8]) -> std::io::Result<()>,
    ) -> std::io::Result<()> {
        self.visit_entries_filtered(bytes, false, visit)
    }
    /// Advisory directory hints avoid opening every regular payload while
    /// looking up a workspace parent. Callers still open and verify directories.
    pub(crate) fn visit_directories(
        &self,
        bytes: &mut [u8; 4096],
        visit: &mut impl FnMut(&[u8]) -> std::io::Result<()>,
    ) -> std::io::Result<()> {
        self.visit_entries_filtered(bytes, true, visit)
    }
    fn visit_entries_filtered(
        &self,
        bytes: &mut [u8; 4096],
        directories_only: bool,
        visit: &mut impl FnMut(&[u8]) -> std::io::Result<()>,
    ) -> std::io::Result<()> {
        #[cfg(target_os = "macos")]
        {
            use std::os::fd::{AsRawFd, FromRawFd};
            // A new open file description isolates nested traversal offsets.
            // SAFETY: trusted dot resolves against the retained actual directory;
            // no public pathname is reopened and the returned FD is owned below.
            let fd = unsafe {
                libc::openat(
                    self.directory.as_raw_fd(),
                    c".".as_ptr(),
                    libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
                )
            };
            if fd < 0 {
                return Err(std::io::Error::last_os_error());
            }
            // SAFETY: openat returned a fresh descriptor owned by this File.
            let directory = unsafe { File::from_raw_fd(fd) };
            if file_identity(&directory).map_err(native_io)? != self.identity {
                return Err(std::io::ErrorKind::InvalidInput.into());
            }
            let mut attributes: libc::attrlist = unsafe { std::mem::zeroed() };
            attributes.bitmapcount = libc::ATTR_BIT_MAP_COUNT;
            attributes.commonattr = libc::ATTR_CMN_NAME | libc::ATTR_CMN_RETURNED_ATTRS;
            if directories_only {
                attributes.commonattr |= libc::ATTR_CMN_OBJTYPE;
            }
            loop {
                // SAFETY: actual directory FD, bounded writable caller scratch
                // and initialized attrlist. No libc DIR or path expansion.
                let count = unsafe {
                    libc::getattrlistbulk(
                        directory.as_raw_fd(),
                        (&mut attributes as *mut libc::attrlist).cast(),
                        bytes.as_mut_ptr().cast(),
                        bytes.len(),
                        0,
                    )
                };
                if count < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                if count == 0 {
                    return Ok(());
                }
                let mut offset = 0usize;
                for _ in 0..count {
                    if offset + 32 > bytes.len() {
                        return Err(std::io::ErrorKind::InvalidData.into());
                    }
                    let length =
                        u32::from_ne_bytes(bytes[offset..offset + 4].try_into().unwrap()) as usize;
                    if length < 32 || offset + length > bytes.len() {
                        return Err(std::io::ErrorKind::InvalidData.into());
                    }
                    let relative =
                        i32::from_ne_bytes(bytes[offset + 24..offset + 28].try_into().unwrap());
                    let name_len =
                        u32::from_ne_bytes(bytes[offset + 28..offset + 32].try_into().unwrap())
                            as usize;
                    let start = (offset + 24)
                        .checked_add_signed(relative as isize)
                        .ok_or(std::io::ErrorKind::InvalidData)?;
                    let end = start
                        .checked_add(name_len)
                        .ok_or(std::io::ErrorKind::InvalidData)?;
                    if name_len == 0
                        || start < offset
                        || end > offset + length
                        || bytes[end - 1] != 0
                    {
                        return Err(std::io::ErrorKind::InvalidData.into());
                    }
                    let name = &bytes[start..end - 1];
                    let returned =
                        u32::from_ne_bytes(bytes[offset + 4..offset + 8].try_into().unwrap());
                    let known_non_directory = if directories_only
                        && returned & libc::ATTR_CMN_OBJTYPE != 0
                    {
                        if length < 36 {
                            return Err(std::io::ErrorKind::InvalidData.into());
                        }
                        // Darwin vnode_type_t: VNON=0, VREG=1, VDIR=2. An
                        // unavailable type falls back to the verified open.
                        let kind =
                            u32::from_ne_bytes(bytes[offset + 32..offset + 36].try_into().unwrap());
                        kind != 0 && kind != 2
                    } else {
                        false
                    };
                    if name != b"." && name != b".." && !known_non_directory {
                        visit(name)?;
                    }
                    offset += length;
                }
            }
        }
        #[cfg(target_os = "linux")]
        {
            use std::os::fd::AsRawFd;
            if unsafe { libc::lseek(self.directory.as_raw_fd(), 0, libc::SEEK_SET) } < 0 {
                return Err(std::io::Error::last_os_error());
            }
            loop {
                // SAFETY: Linux getdents64 ABI and fixed writable buffer.
                let count = unsafe {
                    libc::syscall(
                        libc::SYS_getdents64,
                        self.directory.as_raw_fd(),
                        bytes.as_mut_ptr(),
                        bytes.len(),
                    )
                };
                if count < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                if count == 0 {
                    return Ok(());
                }
                let mut offset = 0usize;
                while offset < count as usize {
                    if offset + 20 > count as usize {
                        return Err(std::io::ErrorKind::InvalidData.into());
                    }
                    let length =
                        u16::from_ne_bytes(bytes[offset + 16..offset + 18].try_into().unwrap())
                            as usize;
                    if length < 20 || offset + length > count as usize {
                        return Err(std::io::ErrorKind::InvalidData.into());
                    }
                    let field = &bytes[offset + 19..offset + length];
                    let end = field
                        .iter()
                        .position(|x| *x == 0)
                        .ok_or(std::io::ErrorKind::InvalidData)?;
                    let name = &field[..end];
                    let kind = bytes[offset + 18];
                    if name != b"."
                        && name != b".."
                        && (!directories_only || kind == libc::DT_UNKNOWN || kind == libc::DT_DIR)
                    {
                        visit(name)?;
                    }
                    offset += length;
                }
            }
        }
        #[cfg(windows)]
        {
            let _ = directories_only;
            // Native directory queries require aligned output. Caller scratch
            // may be a byte field within a larger prepared object.
            let padding = bytes.as_ptr().align_offset(8);
            let bytes = &mut bytes[padding..];
            use std::os::windows::io::AsRawHandle;
            use windows_sys::Win32::Storage::FileSystem::{
                FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, SYNCHRONIZE,
            };
            use windows_sys::{
                Wdk::Storage::FileSystem::{FileNamesInformation, NtQueryDirectoryFile},
                Win32::{Foundation::STATUS_NO_MORE_FILES, System::IO::IO_STATUS_BLOCK},
            };
            // Reentrant scans need distinct kernel cursors; duplicating a
            // handle would still share the outer enumeration's file object.
            let directory = self.reopen_pinned_directory(
                FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES | SYNCHRONIZE,
            )?;
            let mut first = true;
            loop {
                let mut status: IO_STATUS_BLOCK = unsafe { std::mem::zeroed() };
                // SAFETY: synchronous directory handle and fixed writable
                // FILE_NAMES_INFORMATION buffer; request one entry per call.
                let result = unsafe {
                    NtQueryDirectoryFile(
                        directory.as_raw_handle(),
                        std::ptr::null_mut(),
                        None,
                        std::ptr::null(),
                        &mut status,
                        bytes.as_mut_ptr().cast(),
                        bytes.len() as u32,
                        FileNamesInformation,
                        true,
                        std::ptr::null(),
                        first,
                    )
                };
                first = false;
                if result == STATUS_NO_MORE_FILES {
                    return Ok(());
                }
                if result < 0 {
                    return Err(std::io::Error::from_raw_os_error(unsafe {
                        windows_sys::Win32::Foundation::RtlNtStatusToDosError(result)
                    } as i32)
                    .into());
                }
                let length = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
                if length > bytes.len() - 12 || length % 2 != 0 {
                    return Err(std::io::ErrorKind::InvalidData.into());
                }
                // Decode into the disjoint second half of the SAME caller
                // buffer. No per-depth stack/Vec name allocation, and no lossy
                // interpretation of unpaired UTF-16 surrogates.
                if length > 2036 {
                    return Err(std::io::ErrorKind::InvalidData.into());
                }
                let (input, output) = bytes.split_at_mut(2048);
                let mut written = 0usize;
                for scalar in char::decode_utf16(
                    input[12..12 + length]
                        .chunks_exact(2)
                        .map(|unit| u16::from_le_bytes(unit.try_into().unwrap())),
                ) {
                    let scalar = scalar.map_err(|_| std::io::ErrorKind::InvalidData)?;
                    let mut encoded = [0u8; 4];
                    let text = scalar.encode_utf8(&mut encoded).as_bytes();
                    let end = written
                        .checked_add(text.len())
                        .ok_or(std::io::ErrorKind::InvalidData)?;
                    if end > output.len() {
                        return Err(std::io::ErrorKind::InvalidData.into());
                    }
                    output[written..end].copy_from_slice(text);
                    written = end;
                }
                let name = &output[..written];
                if name != b"." && name != b".." {
                    visit(name)?;
                }
            }
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
        Err(std::io::ErrorKind::Unsupported.into())
    }
    pub(crate) fn contains_only(
        &self,
        allowed: Option<&[u8]>,
        bytes: &mut [u8; 4096],
        grant: &mut MutationGrant,
    ) -> Result<bool, FixedControlError> {
        let mut seen = false;
        let mut stopped = false;
        let mut exhausted = None;
        let result = self.visit_entries(bytes, &mut |name| {
            if let Err(error) = grant.take_entry() {
                exhausted = Some(error);
                return Err(std::io::ErrorKind::Interrupted.into());
            }
            if !seen && allowed == Some(name) {
                seen = true;
                Ok(())
            } else {
                stopped = true;
                Err(std::io::ErrorKind::Interrupted.into())
            }
        });
        if let Some(error) = exhausted {
            return Err(error.into());
        }
        if stopped {
            return Ok(false);
        }
        result?;
        Ok(true)
    }
}
