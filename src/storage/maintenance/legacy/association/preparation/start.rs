use crate::storage::maintenance::legacy::association::{
    CleanupMemory, File, LegacyAssociationPreparation, LegacyIssue, Path, ReferenceEpoch,
    RootedDirectory,
};

pub(super) mod directories;
mod memory;
mod request;

impl LegacyAssociationPreparation {
    pub(crate) fn new(
        database: File,
        manifest: File,
        artifact_root: RootedDirectory,
        artifact_root_path: &Path,
        repository_root: &Path,
        source_epoch: ReferenceEpoch,
        memory: &CleanupMemory,
    ) -> Result<Self, LegacyIssue> {
        request::prepare(
            request::Inputs {
                database,
                manifest,
                artifact_root,
                artifact_root_path,
                repository_root,
                source_epoch,
            },
            memory,
        )
    }
}
