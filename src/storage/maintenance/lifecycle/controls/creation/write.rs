use crate::storage::locks::{FileIdentity, RootedDirectory};
use std::io::Write;

mod contents;
mod identity;

pub(super) fn create(
    root: &RootedDirectory,
    name: &[u8],
    bytes: &[u8],
    readback: &mut [u8],
) -> std::io::Result<FileIdentity> {
    let mut file = root.create_new(name)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    contents::verify(&mut file, bytes, readback)?;
    identity::verify(root, name, &file)
}
