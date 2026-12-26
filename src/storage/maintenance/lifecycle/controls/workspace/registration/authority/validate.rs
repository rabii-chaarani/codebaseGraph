use super::WorkspaceOwnerCapability;
use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::controls::workspace::binding::parent;

mod owner;

pub(super) fn current(capability: &WorkspaceOwnerCapability<'_, '_>) -> Result<bool, NativeError> {
    let Some(parent) = capability.mutation.artifact_root_producer_capability()? else {
        return Ok(false);
    };
    let registration = capability.registration;
    if !registration.revalidate()? || !owner::is_current(capability)? {
        return Ok(false);
    }
    Ok(capability
        .gate
        .verifies(&registration.startup.gate, capability.gate.mode())?
        && parent.revalidate()?
        && parent::matches(&registration.startup.scope, &parent))
}
