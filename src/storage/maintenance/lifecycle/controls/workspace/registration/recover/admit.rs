use super::{LockedFile, NativeError, ReferenceDomain, ReferenceMutation, WorkspaceRegistration};
use crate::storage::locks::{open_existing_shared_coordination, path_identity};
use crate::storage::maintenance::lifecycle::controls::invalid_control_io;
use crate::storage::maintenance::lifecycle::ownership::PublicationRootAuthority;

pub(super) fn verify(
    registration: &WorkspaceRegistration,
    domain: &ReferenceDomain,
    owner: &LockedFile,
    mutation: &ReferenceMutation<'_>,
    kind: u8,
) -> Result<(), NativeError> {
    if registration.startup.scope.kind != kind
        || !domain.revalidate()?
        || path_identity(&registration.startup.gate)? != registration.startup.scope.startup_gate
    {
        return Err(invalid_control_io().into());
    }
    let gate = open_existing_shared_coordination(&registration.startup.gate)?;
    let capability = super::super::authority::WorkspaceOwnerCapability {
        registration,
        owner,
        mutation,
        gate: &gate,
    };
    if !capability.revalidate()? {
        return Err(invalid_control_io().into());
    }
    registration.startup_binding().read_control()?;
    Ok(())
}
