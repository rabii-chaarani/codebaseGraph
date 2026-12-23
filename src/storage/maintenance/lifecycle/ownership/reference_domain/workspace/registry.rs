use std::path::{Path, PathBuf};

use super::ReferenceDomain;

impl ReferenceDomain {
    pub(crate) fn workspace_registry(
        &self,
        kind: u8,
        state_root: Option<&Path>,
    ) -> Option<PathBuf> {
        match (self.scope.kind, kind) {
            (1, 1) => Some(self.destination_root.join("runs")),
            (1, 2) => Some(self.destination_root.join("workers")),
            (1, 3) => Some(self.destination_root.join("phases")),
            (2, 1) => Some(
                state_root
                    .unwrap_or(&self.destination_root)
                    .join("direct-runs"),
            ),
            (2, 2) | (2, 3) => self.direct_registry(kind),
            _ => None,
        }
    }
}
