use std::{fs::File, io};

pub(super) fn private(file: File) -> io::Result<File> {
    // tempfile's Unix fallback ignores unlink failures. Check the handle
    // before writing any decoded data on filesystems without O_TMPFILE.
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if file.metadata()?.nlink() != 0 {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
    }
    Ok(file)
}

#[cfg(all(test, unix))]
#[test]
fn linked_scratch_is_rejected_before_writing() {
    let named = tempfile::NamedTempFile::new().unwrap();
    assert_eq!(
        private(named.reopen().unwrap()).unwrap_err().kind(),
        io::ErrorKind::PermissionDenied
    );
    assert_eq!(named.as_file().metadata().unwrap().len(), 0);
    assert!(private(tempfile::tempfile().unwrap()).is_ok());
}
