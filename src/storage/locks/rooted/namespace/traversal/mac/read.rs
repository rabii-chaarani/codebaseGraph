use super::{io, RootedDirectory};
use crate::storage::locks::{file_identity, rooted::anchor::native::native_io};
use std::{
    fs::File,
    os::fd::{AsRawFd, FromRawFd},
};

pub(super) fn reopen(root: &RootedDirectory) -> io::Result<File> {
    // A new open file description isolates nested traversal offsets.
    // SAFETY: trusted dot resolves against the retained actual directory;
    // no public pathname is reopened and the returned FD is owned below.
    let fd = unsafe {
        libc::openat(
            root.directory.as_raw_fd(),
            c".".as_ptr(),
            libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
        )
    };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: openat returned a fresh descriptor owned by this File.
    let directory = unsafe { File::from_raw_fd(fd) };
    if file_identity(&directory).map_err(native_io)? != root.identity {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    Ok(directory)
}

pub(super) fn attributes(directories_only: bool) -> libc::attrlist {
    let mut attributes: libc::attrlist = unsafe { std::mem::zeroed() };
    attributes.bitmapcount = libc::ATTR_BIT_MAP_COUNT;
    attributes.commonattr = libc::ATTR_CMN_NAME | libc::ATTR_CMN_RETURNED_ATTRS;
    if directories_only {
        attributes.commonattr |= libc::ATTR_CMN_OBJTYPE;
    }
    attributes
}

pub(super) fn read_batch(
    directory: &File,
    attributes: &mut libc::attrlist,
    bytes: &mut [u8; 4096],
) -> io::Result<libc::c_int> {
    // SAFETY: actual directory FD, bounded writable caller scratch
    // and initialized attrlist. No libc DIR or path expansion.
    let count = unsafe {
        libc::getattrlistbulk(
            directory.as_raw_fd(),
            (attributes as *mut libc::attrlist).cast(),
            bytes.as_mut_ptr().cast(),
            bytes.len(),
            0,
        )
    };
    if count < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(count)
}
