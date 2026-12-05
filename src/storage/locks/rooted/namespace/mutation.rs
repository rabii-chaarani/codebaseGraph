mod remove;
mod rename;

use crate::storage::locks::rooted::anchor::native::native_io;
use crate::storage::locks::{file_identity, FileIdentity};
use std::{fs::File, io};

fn check_identity(file: &File, expected: FileIdentity, mismatch: io::ErrorKind) -> io::Result<()> {
    if file_identity(file).map_err(native_io)? != expected {
        return Err(mismatch.into());
    }
    Ok(())
}
