use super::LockAttempt;
use std::io;

pub(in crate::storage::locks) fn classify(result: io::Result<()>) -> io::Result<LockAttempt> {
    match result {
        Ok(()) => Ok(LockAttempt::Acquired),
        Err(error) if is_lock_contended(&error) => Ok(LockAttempt::Contended),
        Err(error) => Err(error),
    }
}

pub(crate) fn is_lock_contended(error: &io::Error) -> bool {
    let expected = fs2::lock_contended_error();
    error.kind() == io::ErrorKind::WouldBlock
        || (error.raw_os_error().is_some() && error.raw_os_error() == expected.raw_os_error())
}
