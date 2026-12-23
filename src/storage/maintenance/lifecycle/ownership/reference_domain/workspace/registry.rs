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

impl ReferenceDomain {
    /// A terminal phase still needs its registered run for the parent proof.
    /// This observation can only defer new work, never authorize removal.
    pub(crate) fn managed_run_waits_for_phases(&self, root: &Path) -> bool {
        if self.scope.kind != 1 || root.parent() != self.reference_roots[1].as_deref() {
            return false;
        }
        self.require_empty_phase_registry().is_err()
    }

    fn require_empty_phase_registry(&self) -> std::io::Result<()> {
        use crate::storage::locks::RootedDirectory;

        let storage =
            RootedDirectory::open_readonly_root(&self.destination_root, self.scope.destination)?;
        let phases = match storage.open_directory_readonly(b"phases") {
            Ok(phases) => phases,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        phases.visit_entries(&mut [0; 4096], &mut |_| {
            Err(std::io::ErrorKind::DirectoryNotEmpty.into())
        })
    }
}
