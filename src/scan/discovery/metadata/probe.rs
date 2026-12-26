use std::{fs::OpenOptions, io, path::Path};

pub(super) fn digest(path: &Path, cancelled: &dyn Fn() -> bool) -> io::Result<String> {
    // Discovery and open can race with a replacement. Never wait for a
    // writer on a FIFO or hash a device in the monitoring process.
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "source changed type during refresh",
        ));
    }
    crate::hash::digest_file(file, cancelled)
}
