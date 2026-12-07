use super::super::super::invalid_control_io;
use super::{FileIdentity, RootedDirectory};
use crate::error::NativeError;
use crate::storage::locks::file_identity;

pub(super) fn verify(
    root: &RootedDirectory,
    name: &[u8],
    file: &std::fs::File,
) -> std::io::Result<FileIdentity> {
    let identity = file_identity(file).map_err(control_io)?;
    let named = root.open_existing(name)?;
    if file_identity(&named).map_err(control_io)? != identity {
        return Err(invalid_control_io());
    }
    Ok(identity)
}

fn control_io(error: NativeError) -> std::io::Error {
    match error {
        NativeError::Io(error) => error,
        _ => invalid_control_io(),
    }
}
