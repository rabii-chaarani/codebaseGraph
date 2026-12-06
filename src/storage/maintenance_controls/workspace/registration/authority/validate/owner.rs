use super::{NativeError, WorkspaceOwnerCapability};
use crate::storage::locks::LockMode;

pub(super) fn is_current(
    capability: &WorkspaceOwnerCapability<'_, '_>,
) -> Result<bool, NativeError> {
    let registration = capability.registration;
    Ok(capability.owner.verifies(
        &registration.startup.root.join("lease.lock"),
        LockMode::Exclusive,
    )? && capability.owner.identity()? == registration.startup.scope.owner
        && capability.owner.coordination_incarnation()? == Some(registration.startup.scope.nonce))
}
