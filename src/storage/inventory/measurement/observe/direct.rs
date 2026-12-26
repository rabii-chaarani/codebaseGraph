use std::path::Path;

use crate::storage::inventory::{direct_geometry, DirectPair};

use super::super::walker::{roles::Role, Walker};
use crate::storage::inventory::physical::root as open;

pub(super) fn observe_references(walker: &mut Walker<'_>, manifest: &Path) {
    let Some(parent) = manifest.parent() else {
        return;
    };
    if let (Ok(root), Some(name)) = (open(parent), manifest.file_name()) {
        if root
            .open_readonly_file(name.as_encoded_bytes())
            .and_then(|file| walker.scan_references(file))
            .is_err()
        {
            walker.measurement.references_complete = false;
        }
    }
}

impl Walker<'_> {
    pub(in crate::storage::inventory::measurement) fn observe_direct(
        &mut self,
        pair: Option<&DirectPair>,
        artifacts: Option<&Path>,
    ) {
        let Some(pair) = pair else {
            return;
        };
        let mut observe_file = |path: &Path| {
            if self.file(path).is_err() {
                self.mark_unmeasurable();
            }
        };
        observe_file(&pair.database);
        observe_file(&pair.manifest);
        for path in direct_geometry::sidecars(&pair.database) {
            observe_file(&path);
        }
        if let Some(artifacts) = artifacts {
            if open(artifacts)
                .and_then(|root| self.walk(root, Role::Artifacts, artifacts))
                .is_err()
            {
                self.mark_unmeasurable();
            }
        }
    }
}
