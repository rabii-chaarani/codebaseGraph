use std::fs::File;
use std::io;

pub(in crate::storage::inventory::measurement::walker::references) fn read(
    file: &File,
    offset: u64,
    output: &mut [u8],
) -> io::Result<usize> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        file.read_at(output, offset)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        file.seek_read(output, offset)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (file, offset, output);
        Err(io::ErrorKind::Unsupported.into())
    }
}
