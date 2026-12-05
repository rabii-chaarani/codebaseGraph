use super::super::super::super::locks::RootedDirectory;
use super::super::super::super::maintenance_controls::RootPublicationLease;
use super::super::{lease_scope::scope, scope::observe_scope, PAYLOAD_NAME};
use crate::error::NativeError;

pub(super) fn allows(
    lease: &RootPublicationLease<'_, '_>,
    root: &RootedDirectory,
    directory: &RootedDirectory,
) -> Result<bool, NativeError> {
    Ok(lease.revalidate_existing()?
        && observe_scope(root)? == Some(scope(lease))
        && matches!(directory.open_readonly_file(PAYLOAD_NAME),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound))
}
