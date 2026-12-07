use crate::storage::maintenance::legacy::association::{
    CleanupMemory, File, LegacyAssociationPreparation, LegacyCheckpoint, LegacyIssue, Path,
    RootedDirectory,
};

mod identity;
mod state;

impl LegacyAssociationPreparation {
    pub(crate) fn restore(
        database: File,
        manifest: File,
        artifact_root: RootedDirectory,
        artifact_root_path: &Path,
        repository_root: &Path,
        checkpoint: LegacyCheckpoint,
        memory: &CleanupMemory,
    ) -> Result<Self, LegacyIssue> {
        identity::context(
            &checkpoint,
            artifact_root_path,
            repository_root,
            &artifact_root,
        )?;
        let mut job = Self::new(
            database,
            manifest,
            artifact_root,
            artifact_root_path,
            repository_root,
            checkpoint.expected.clone(),
            memory,
        )?;
        identity::source(&mut job, &checkpoint)?;
        state::restore(&mut job, checkpoint, memory)?;
        Ok(job)
    }
}
