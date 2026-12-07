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
