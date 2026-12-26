use crate::storage::maintenance::legacy::association::{
    context_digest, open_cache, LegacyAssociationPreparation, LegacyCheckpoint, LegacyIssue, Path,
    RootedDirectory, Stage,
};

pub(super) fn context(
    checkpoint: &LegacyCheckpoint,
    artifacts: &Path,
    repository: &Path,
    root: &RootedDirectory,
) -> Result<(), LegacyIssue> {
    if checkpoint.stage == Stage::Done
        || context_digest(artifacts, repository) != checkpoint.context
        || checkpoint.cache_root != root.identity()
    {
        return Err(LegacyIssue::Changed);
    }
    Ok(())
}

pub(super) fn source(
    job: &mut LegacyAssociationPreparation,
    checkpoint: &LegacyCheckpoint,
) -> Result<(), LegacyIssue> {
    job.backup = checkpoint.backup;
    if let Some(backup) = job.backup {
        let _ = open_cache(&job.artifact_root, backup.key, job.backup)?;
    }
    if job.database_stamp != checkpoint.database || job.manifest_stamp != checkpoint.manifest {
        return Err(LegacyIssue::Changed);
    }
    Ok(())
}
