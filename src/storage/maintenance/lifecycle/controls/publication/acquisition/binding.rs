use super::super::super::{PublisherBinding, BINDING_BYTES};
use super::{NativeError, PublicationRootAuthority};
use crate::storage::locks::RootedDirectory;
use std::fs::File;

mod image;
mod recheck;

pub(super) use recheck::same_name;

pub(super) struct BoundRoot {
    pub(super) directory: RootedDirectory,
    pub(super) image: Image,
}

pub(super) struct Image {
    pub(super) file: File,
    pub(super) record: PublisherBinding,
    bytes: [u8; BINDING_BYTES],
}

pub(super) fn prepare(
    capability: &dyn PublicationRootAuthority,
) -> Result<Option<BoundRoot>, NativeError> {
    if !capability.revalidate()? {
        return Ok(None);
    }
    let directory = RootedDirectory::open(capability.root(), capability.root_identity())?;
    let Some(image) = image::read(&directory)? else {
        return Ok(None);
    };
    let record = image.record;
    if record.root != capability.root_identity()
        || record.coordination != capability.coordination_identity()
        || record.incarnation != capability.incarnation()
    {
        return Ok(None);
    }
    Ok(Some(BoundRoot { directory, image }))
}
