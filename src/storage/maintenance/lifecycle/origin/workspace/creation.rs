mod control;
mod receipt;

pub(crate) use control::record_created_workspace_control;
use receipt::write_bound;
#[cfg(test)]
pub(super) use receipt::write_synced;

use super::WorkspaceOriginFacts;
use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::controls::WorkspaceCreatedDirectory;
#[cfg(unix)]
use crate::storage::maintenance::lifecycle::controls::WorkspaceCreatedFifo;

#[cfg(test)]
use crate::storage::maintenance::lifecycle::controls::WorkspaceOutputFile;

/// Record a real exclusive creation before any payload bytes are written.
#[cfg(test)]
pub(crate) fn record_created_workspace_output(
    output: &WorkspaceOutputFile,
) -> Result<(), NativeError> {
    let mut receipt = output.create_origin()?;
    let bound = WorkspaceOriginFacts::bound(output.origin_binding(), receipt.identity());
    write_bound(
        &mut receipt,
        bound,
        "workspace_creation_origin_readback_changed",
    )
}

/// Creation-only proof held by the producer with the actual FIFO and registry pin.
#[cfg(unix)]
pub(crate) fn record_created_workspace_fifo(
    output: &WorkspaceCreatedFifo,
) -> Result<(), NativeError> {
    let mut receipt = output.create_origin()?;
    let mut bound = WorkspaceOriginFacts::bound(output.origin_binding(), receipt.identity());
    bound.fifo = true;
    write_bound(
        &mut receipt,
        bound,
        "workspace_fifo_origin_readback_changed",
    )
}

/// Record a new directory's creation. Removal separately proves incarnation and atomic emptiness.
pub(crate) fn record_created_workspace_directory(
    output: &WorkspaceCreatedDirectory,
) -> Result<(), NativeError> {
    let mut receipt = output.create_origin()?;
    let mut bound = WorkspaceOriginFacts::bound(output.origin_binding(), receipt.identity());
    bound.directory = true;
    write_bound(
        &mut receipt,
        bound,
        "workspace_directory_origin_readback_changed",
    )
}
