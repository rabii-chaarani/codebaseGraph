use crate::storage::locks::RootedDirectory;
use {
    crate::storage::maintenance::lifecycle::generations::error::generation_error,
    crate::storage::maintenance::lifecycle::generations::error::GenerationError,
};

use super::{directory, PreparedGenerationRootRemoval};

impl PreparedGenerationRootRemoval {
    #[cfg(test)]
    pub(in crate::storage::maintenance::lifecycle::generations) fn fail_after_transport_step(
        &mut self,
        step: usize,
    ) {
        self.scratch.fail_after_transport_step(step);
    }

    /// Completion-record replay observation; not a removed-generation token.
    /// The caller must also match its durable completion record to this proof.
    pub(crate) fn observed_completed(&self) -> Result<bool, GenerationError> {
        if !self.scratch.observed_committed_idle() {
            return Ok(false);
        }
        let root = RootedDirectory::open_readonly_root(&self.storage, self.records.origin.managed)
            .map_err(|e| GenerationError::Io(e.kind()))?;
        directory::missing(
            &root,
            (
                &self.records.origin.generation,
                self.records.origin.generation_len,
            ),
        )
        .map_err(generation_error)
    }
}
