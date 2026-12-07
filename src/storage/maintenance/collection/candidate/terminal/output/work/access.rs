use super::TerminalWork;
use std::path::Path;

impl TerminalWork {
    pub(in crate::storage::maintenance::collection::candidate) fn root(&self) -> &Path {
        self.ready.root()
    }

    #[cfg(all(test, target_os = "macos"))]
    pub(in crate::storage::maintenance::collection::candidate) fn origin(
        &self,
    ) -> &crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts {
        &self.retirement.origin
    }

    pub(in crate::storage::maintenance::collection::candidate) fn release_payload(&mut self) {
        drop(self.held_payload.take());
    }
}
