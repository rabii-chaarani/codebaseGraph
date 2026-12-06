use super::super::workspace_fifo_pin_name;
use super::{NativeError, WorkspaceCreatedFifo, WorkspaceOutputLease};
use crate::storage::locks::{file_identity, CreatedContainmentFifo, RootedDirectory};
use crate::storage::maintenance::lifecycle::controls::workspace::output::creation::binding;

pub(super) fn bind(
    scope: WorkspaceOutputLease,
    parent: RootedDirectory,
    created: CreatedContainmentFifo,
    operation: [u8; 32],
) -> Result<WorkspaceCreatedFifo, NativeError> {
    let binding = binding::created(
        &scope.binding,
        parent.identity(),
        file_identity(created.file())?,
        operation,
        b"writers.fifo",
    );
    // The primary build keeps the FIFO if optional cleanup pinning fails.
    // Receipt creation verifies both live names before attesting the FIFO.
    let pin = parent
        .pin_created_containment_fifo(&created, &scope.origins, &workspace_fifo_pin_name(&binding))
        .ok();
    Ok(WorkspaceCreatedFifo {
        created,
        pin,
        parent,
        binding,
        scope,
    })
}
