use super::Inputs;
use std::fs::File;
use {
    crate::storage::inventory::MaintenanceTarget, crate::storage::locks::FixedControlScratch,
    crate::storage::maintenance::collection::references::manifest_reference_context,
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
};
use {
    crate::storage::maintenance::collection::references::scan::direct_destination,
    crate::storage::maintenance::collection::references::scan::managed_storage,
    crate::storage::maintenance::collection::references::ArtifactReferences,
    crate::storage::maintenance::collection::references::ReferenceIssue,
};

impl Inputs<'_, '_> {
    pub(in crate::storage::maintenance::collection::references) fn observe(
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

    pub(in crate::storage::maintenance::collection::references::scan) fn read_manifest(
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
