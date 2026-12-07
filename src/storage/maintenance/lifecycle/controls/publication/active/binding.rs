use super::super::super::{PublisherBinding, BINDING_BYTES};
use super::super::read_exact_image;
use super::{NativeError, RootPublicationLease};
use crate::storage::locks::file_identity;
use std::fs::File;

pub(super) fn matches(
    lease: &RootPublicationLease<'_, '_>,
    binding: &File,
) -> Result<bool, NativeError> {
    Ok(file_identity(binding)? == lease.binding_identity
        && read_exact_image::<BINDING_BYTES>(binding)
            .ok()
            .and_then(|bytes| PublisherBinding::decode(&bytes).ok())
            == Some(lease.binding))
}
