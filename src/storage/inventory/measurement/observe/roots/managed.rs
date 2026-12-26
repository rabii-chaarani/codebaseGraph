use std::path::Path;

use crate::storage::locks::RootedDirectory;

use super::super::super::walker::{roles::Role, Walker};

mod active;

impl Walker<'_> {
    pub(super) fn observe_managed_references(&mut self, root: RootedDirectory, storage: &Path) {
        if self.observe_active(&root, storage).is_err() {
            self.measurement.references_complete = false;
            self.measurement.complete = false;
        }
        // Retained objects take priority over aliases in the general state walk.
        match root.open_directory_readonly(b"artifacts") {
            Ok(artifacts) => {
                if self
                    .walk(artifacts, Role::Artifacts, &storage.join("artifacts"))
                    .is_err()
                {
                    self.mark_unmeasurable();
                }
            }
            Err(_) => self.measurement.complete = false,
        }
    }
}
