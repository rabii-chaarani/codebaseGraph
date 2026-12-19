use super::native::DIRECTORY_NOT_EMPTY;
use std::io;

pub(crate) fn is_directory_not_empty(error: &io::Error) -> bool {
    DIRECTORY_NOT_EMPTY.is_some() && error.raw_os_error() == DIRECTORY_NOT_EMPTY
}

pub(crate) fn directory_not_empty_error() -> io::Error {
    DIRECTORY_NOT_EMPTY
        .map(io::Error::from_raw_os_error)
        .unwrap_or_else(|| io::Error::other("directory not empty"))
}
