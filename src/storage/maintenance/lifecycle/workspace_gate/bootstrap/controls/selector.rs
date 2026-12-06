use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use {
    crate::storage::maintenance::lifecycle::controls::encode_commit,
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::COMMIT_BYTES,
    crate::storage::maintenance::lifecycle::controls::SELECTOR_BYTES,
};

use super::super::super::errors::invalid;
use super::super::super::transport::names::SELECTOR;
use super::super::files::create_image;

pub(super) fn write(
    root: &RootedDirectory,
    nonce: [u8; 32],
    digest: [u8; 32],
) -> Result<FileIdentity, NativeError> {
    let mut selector = [0; SELECTOR_BYTES];
    encode_commit(
        &mut selector[..COMMIT_BYTES],
        &nonce,
        CommitFact {
            generation: 0,
            active: 0,
            slot_digest: digest,
        },
    )
    .map_err(|_| invalid())?;
    create_image(root, SELECTOR, &selector)
}
