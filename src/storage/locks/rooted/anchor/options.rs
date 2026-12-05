#[cfg(windows)]
mod windows;

use std::fs::OpenOptions;

pub(super) fn directory_options(write: bool) -> OpenOptions {
    #[cfg(not(windows))]
    let _ = write;
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC);
    }
    #[cfg(windows)]
    windows::configure(&mut options, write);
    options
}
