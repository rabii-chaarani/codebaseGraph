use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::ownership::RootCreationAuthority;
use {
    crate::storage::maintenance::lifecycle::controls::PublisherBinding,
    crate::storage::maintenance::lifecycle::controls::BINDING_BYTES,
};

use super::super::errors::invalid;
use super::super::transport::names::BINDING;
use super::controls::WrittenControls;
use super::files::create_image;

pub(super) fn write(
    root: &RootedDirectory,
    destination: &RootedDirectory,
    creation: &RootCreationAuthority<'_>,
    controls: WrittenControls,
    startup_identity: impl FnOnce() -> Result<FileIdentity, NativeError>,
    nonce: [u8; 32],
) -> Result<(), NativeError> {
    let binding = PublisherBinding {
        root: creation.root_identity(),
        coordination: creation.coordination_identity()?,
        data: controls.data,
        selector: controls.selector,
        stream: Some(startup_identity()?),
        incarnation: nonce,
    };
    let mut bytes = [0; BINDING_BYTES];
    binding.encode(&mut bytes).map_err(|_| invalid())?;
    root.sync_namespace()?;
    destination.sync_namespace()?;
    create_image(root, BINDING, &bytes)?;
    root.sync_namespace()?;
    Ok(())
}
