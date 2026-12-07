mod create;
mod name;
mod open;
mod pin;
mod unlink;

use crate::{
    error::NativeError,
    storage::locks::{file_identity, FileIdentity},
};
use std::fs::File;

/// Minted only by this module's successful mkfifoat event.
pub(crate) struct CreatedContainmentFifo {
    file: File,
}
impl CreatedContainmentFifo {
    pub(crate) fn file(&self) -> &File {
        &self.file
    }
}

/// Minted only after the fresh FIFO hardlink and both namespace flushes.
pub(crate) struct CreatedFifoPin {
    file: File,
}
impl CreatedFifoPin {
    pub(crate) fn identity(&self) -> Result<FileIdentity, NativeError> {
        file_identity(&self.file)
    }
}
