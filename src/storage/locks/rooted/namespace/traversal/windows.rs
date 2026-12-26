mod decode;
mod read;

use super::{child_name, io, RootedDirectory};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, SYNCHRONIZE,
};

pub(super) fn visit_entries(
    root: &RootedDirectory,
    bytes: &mut [u8; 4096],
    visit: &mut impl FnMut(&[u8]) -> io::Result<()>,
) -> io::Result<()> {
    // Native directory queries require aligned output. Caller scratch
    // may be a byte field within a larger prepared object.
    let padding = bytes.as_ptr().align_offset(8);
    let bytes = &mut bytes[padding..];
    // Reentrant scans need distinct kernel cursors. Duplicating a handle
    // would share the outer enumeration's file object.
    let directory =
        root.reopen_pinned_directory(FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES | SYNCHRONIZE)?;
    let mut first = true;
    while read::read_name_record(&directory, bytes, first)? {
        first = false;
        let name = decode::filename(bytes)?;
        if child_name(name) {
            visit(name)?;
        }
    }
    Ok(())
}
