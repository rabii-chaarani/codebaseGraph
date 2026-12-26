use std::io;

/// A missing file is expected during observation. Preserve all other I/O errors.
pub(in crate::storage) fn missing_as_none<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::ErrorKind;

    #[test]
    fn only_missing_files_count_as_absent() {
        assert_eq!(missing_as_none(Ok(7)).unwrap(), Some(7));
        assert_eq!(
            missing_as_none::<()>(Err(ErrorKind::NotFound.into())).unwrap(),
            None
        );
        let denied = missing_as_none::<()>(Err(ErrorKind::PermissionDenied.into()));
        assert_eq!(denied.unwrap_err().kind(), ErrorKind::PermissionDenied);
    }
}
