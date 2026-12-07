mod persist;

use super::{File, Header, NativeError, RootedDirectory, WriterLease};
use {
    crate::storage::locks::file_identity, crate::storage::locks::set_created_file_nonce,
    crate::storage::maintenance::lifecycle::retirement::invalid,
};

pub(super) fn write(
    file: &mut File,
    anchor: &RootedDirectory,
    writer: &WriterLease,
    key: [u8; 64],
) -> Result<Header, NativeError> {
    let mut nonce = [0; 32];
    getrandom::fill(&mut nonce).map_err(|_| invalid("direct_marker_entropy_unavailable"))?;
    let header = Header {
        root: anchor.identity(),
        writer: writer.identity()?,
        control: file_identity(file)?,
        key,
        nonce,
    };
    set_created_file_nonce(file, &header.nonce)?;
    persist::write(file, anchor, header)?;
    Ok(header)
}
