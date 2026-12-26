use super::super::{invalid_control_io, BINDING_NAME};
use super::{write, FreshPublicationRoot, PublicationFactoryScratch, PublisherBinding};
use crate::storage::locks::FileIdentity;

pub(super) fn publish(
    fresh: &FreshPublicationRoot<'_>,
    scratch: &mut PublicationFactoryScratch,
    nonce: [u8; 32],
    data: [FileIdentity; 2],
    selector: FileIdentity,
    stream: FileIdentity,
) -> std::io::Result<PublisherBinding> {
    let root = fresh.anchor();
    let binding = PublisherBinding {
        root: root.identity(),
        coordination: fresh.coordination_identity()?,
        data,
        selector,
        stream: Some(stream),
        incarnation: nonce,
    };
    binding
        .encode(&mut scratch.binding)
        .map_err(|_| invalid_control_io())?;
    write::create(root, BINDING_NAME, &scratch.binding, &mut scratch.readback)?;
    root.sync_namespace()?;
    Ok(binding)
}
