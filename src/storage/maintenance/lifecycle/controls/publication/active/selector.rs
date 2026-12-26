use super::super::super::{decode_commit, COMMIT_BYTES, SELECTOR_BYTES};
use super::super::read_exact_image;
use super::{NativeError, RootPublicationLease};
use crate::storage::locks::{file_identity, LockMode};
use std::fs::File;

pub(super) fn matches(
    lease: &RootPublicationLease<'_, '_>,
    named: &File,
) -> Result<bool, NativeError> {
    Ok(file_identity(named)? == lease.binding.selector
        && file_identity(lease.selector.file())? == lease.binding.selector
        && read_exact_image::<SELECTOR_BYTES>(lease.selector.file())
            .ok()
            .and_then(|bytes| {
                decode_commit(&bytes[..COMMIT_BYTES], &lease.binding.incarnation).ok()
            })
            == Some(lease.commit)
        && lease.selector.mode() == LockMode::Exclusive
        && lease.directory.identity() == lease.binding.root)
}
