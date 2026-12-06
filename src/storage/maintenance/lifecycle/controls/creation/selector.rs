use super::super::{encode_commit, invalid_control_io, CommitFact, COMMIT_BYTES, SELECTOR_NAME};
use super::{write, PublicationFactoryScratch};
use crate::storage::locks::{FileIdentity, RootedDirectory};

pub(super) fn initialize(
    root: &RootedDirectory,
    nonce: &[u8; 32],
    scratch: &mut PublicationFactoryScratch,
    digest: [u8; 32],
) -> std::io::Result<FileIdentity> {
    scratch.selector.fill(0);
    let first = CommitFact {
        generation: 0,
        active: 0,
        slot_digest: digest,
    };
    encode_commit(&mut scratch.selector[..COMMIT_BYTES], nonce, first)
        .map_err(|_| invalid_control_io())?;
    write::create(
        root,
        SELECTOR_NAME,
        &scratch.selector,
        &mut scratch.readback,
    )
}
