use super::{File, Header, NativeError, RootedDirectory};
use crate::storage::maintenance_retirement::{marker::codec::header::encode_header, BLOCK};
use std::io::Write;

pub(super) fn write(
    file: &mut File,
    anchor: &RootedDirectory,
    header: Header,
) -> Result<(), NativeError> {
    file.write_all(&encode_header(header))?;
    file.write_all(&[0; 2 * BLOCK])?;
    file.sync_all()?;
    anchor.sync_namespace()?;
    Ok(())
}
