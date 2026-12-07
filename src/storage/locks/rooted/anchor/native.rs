use crate::error::NativeError;

pub(in crate::storage::locks::rooted) fn native_io(error: NativeError) -> std::io::Error {
    match error {
        NativeError::Io(error) => error,
        _ => std::io::ErrorKind::InvalidInput.into(),
    }
}
