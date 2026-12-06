mod authority;
mod proof;

use super::{files::named::open_stamped_receipt, lease_scope::scope};
use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::lifecycle::controls::RootPublicationLease;

/// Read-only restoration evidence for an originally created key directory
/// whose payload is absent. The caller must establish all other authority.
pub(crate) fn observe_published_origin_without_payload(
    lease: &RootPublicationLease<'_, '_>,
    root: &RootedDirectory,
    directory: &RootedDirectory,
    key: [u8; 32],
) -> Result<bool, NativeError> {
    if !authority::allows(lease, root, directory)? {
        return Ok(false);
    }
    let Some((file, before)) = open_stamped_receipt(directory)? else {
        return Ok(false);
    };
    let Some(proof) = proof::read(&file, before, scope(lease), directory.identity(), key)? else {
        return Ok(false);
    };
    Ok(proof.is_current(&file, directory)? && authority::allows(lease, root, directory)?)
}
