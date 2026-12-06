use super::{PublisherBinding, BINDING_BYTES, SELECTOR_BYTES, SLOT_BYTES, STREAM_NAME};
use crate::storage::maintenance::lifecycle::ownership::FreshPublicationRoot;

mod binding;
mod data;
mod selector;
mod write;

/// Simultaneous fixed images for the fresh-root publication factory.
pub(crate) struct PublicationFactoryScratch {
    slot: [u8; SLOT_BYTES],
    selector: [u8; SELECTOR_BYTES],
    binding: [u8; BINDING_BYTES],
    readback: [u8; SELECTOR_BYTES],
}

impl PublicationFactoryScratch {
    pub(crate) fn new() -> Self {
        Self {
            slot: [0; SLOT_BYTES],
            selector: [0; SELECTOR_BYTES],
            binding: [0; BINDING_BYTES],
            readback: [0; SELECTOR_BYTES],
        }
    }
}

/// Initialize only a newly created production root backed by fresh evidence.
/// Errors can leave partial controls, so callers keep attestation optional.
pub(crate) fn initialize_publication_controls(
    fresh: &FreshPublicationRoot<'_>,
    scratch: &mut PublicationFactoryScratch,
) -> std::io::Result<PublisherBinding> {
    initialize_creation_controls(fresh, scratch, b"CGBUILD1")
}

pub(in crate::storage) fn initialize_creation_controls(
    fresh: &FreshPublicationRoot<'_>,
    scratch: &mut PublicationFactoryScratch,
    initial: &[u8],
) -> std::io::Result<PublisherBinding> {
    let root = fresh.anchor();
    let nonce = fresh.incarnation();
    let data = data::initialize(root, &nonce, scratch, initial)?;
    let selector = selector::initialize(root, &nonce, scratch, data.digest)?;
    // The empty stream records the initial inode identity.
    let stream = write::create(root, STREAM_NAME, b"", &mut scratch.readback)?;
    root.sync_namespace()?;
    binding::publish(fresh, scratch, nonce, data.identities, selector, stream)
}
