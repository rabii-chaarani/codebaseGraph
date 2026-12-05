use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};

mod selector;
mod slots;

pub(super) struct WrittenControls {
    pub(super) data: [FileIdentity; 2],
    pub(super) selector: FileIdentity,
}

pub(super) fn write(
    root: &RootedDirectory,
    nonce: [u8; 32],
) -> Result<WrittenControls, NativeError> {
    let (data, digest) = slots::write(root, nonce)?;
    let selector = selector::write(root, nonce, digest)?;
    Ok(WrittenControls { data, selector })
}
