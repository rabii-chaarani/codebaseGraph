mod flush;
mod reopen;

use super::RootedDirectory;
use std::io;
use windows_sys::Win32::{Foundation::GENERIC_WRITE, Storage::FileSystem::FILE_READ_ATTRIBUTES};

pub(super) fn flush_namespace(root: &RootedDirectory) -> io::Result<()> {
    // Flush requires write access even when the directory was pinned
    // for observation. Reopen the exact object, excluding the public path.
    let writable = root.reopen_pinned_directory(GENERIC_WRITE | FILE_READ_ATTRIBUTES)?;
    flush::flush_handle(&writable)
}
