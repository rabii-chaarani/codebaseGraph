use super::RootedDirectory;
use std::{io, os::fd::AsRawFd};

pub(super) fn link(
    root: &RootedDirectory,
    source: &[u8; 256],
    registry: &RootedDirectory,
    pin: &[u8; 256],
) -> io::Result<()> {
    // SAFETY: retained source/registry FDs, validated one-component names;
    // zero flags link only the existing entry and never replace a pin.
    if unsafe {
        libc::linkat(
            root.directory.as_raw_fd(),
            source.as_ptr().cast(),
            registry.directory.as_raw_fd(),
            pin.as_ptr().cast(),
            0,
        )
    } != 0
    {
        return Err(std::io::Error::last_os_error());
    }

    Ok(())
}
