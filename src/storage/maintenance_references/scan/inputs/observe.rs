use super::Inputs;
use crate::storage::maintenance_references::{
    scan::{direct_destination, managed_storage},
    ArtifactReferences, ReferenceIssue,
};
use crate::storage::{
    inventory::MaintenanceTarget, locks::FixedControlScratch,
    maintenance_ownership::ReferenceDomain, maintenance_references::manifest_reference_context,
};
use std::fs::File;

impl Inputs<'_, '_> {
    pub(in crate::storage::maintenance_references) fn observe(
        mut self,
        target: &MaintenanceTarget,
        domain: &ReferenceDomain,
        scratch: &mut FixedControlScratch,
    ) -> Result<ArtifactReferences, ReferenceIssue> {
        let mut result = ArtifactReferences {
            referenced: false,
            complete: true,
        };
        let managed = target
            .storage_root
            .as_ref()
            .filter(|path| path.join("artifacts") == domain.artifact_root());
        if let Some(storage) = managed {
            managed_storage::scan(storage, scratch, &mut self, &mut result)?;
        } else {
            direct_destination::scan(target, domain, scratch, &mut self, &mut result)?;
        }
        Ok(result)
    }

    pub(in crate::storage::maintenance_references::scan) fn read_manifest(
        &mut self,
        file: &File,
    ) -> Result<bool, ReferenceIssue> {
        let context = manifest_reference_context(file, self.key, self.memory, self.cancel)?;
        if let Some(context) = context {
            (self.visit)(file, context)?;
        }
        Ok(context.is_some())
    }
}
