use super::super::binding::WorkspaceOutputBinding;
use super::super::lease::WorkspaceOutputLease;
use crate::storage::locks::{CreatedContainmentFifo, CreatedFifoPin, RootedDirectory};
use std::fs::File;

mod create;
mod pin;
mod receipt;

pub(crate) use pin::workspace_fifo_pin_name;

/// An actual mkfifo event that retains the producer guards for its receipt.
pub(crate) struct WorkspaceCreatedFifo {
    created: CreatedContainmentFifo,
    pin: Option<CreatedFifoPin>,
    parent: RootedDirectory,
    binding: WorkspaceOutputBinding,
    scope: WorkspaceOutputLease,
}

impl WorkspaceCreatedFifo {
    pub(crate) fn file(&self) -> &File {
        self.created.file()
    }
}
