use crate::storage::maintenance::legacy::association::{
    CleanupMemory, LegacyAssociationPreparation, LegacyCheckpoint, LegacyIssue, ManifestCursor,
    Stage,
};

pub(super) fn restore(
    job: &mut LegacyAssociationPreparation,
    checkpoint: LegacyCheckpoint,
    memory: &CleanupMemory,
) -> Result<(), LegacyIssue> {
    if checkpoint.stage != Stage::Catalog {
        job.files = checkpoint.files;
        job.cursor = Some(ManifestCursor::resume(
            &job.manifest,
            checkpoint.files,
            checkpoint.next,
            checkpoint.previous,
            memory,
        )?);
        job.stage = checkpoint.stage;
        job.database_sha256 = checkpoint.database_sha256;
        job.manifest_sha256 = checkpoint.manifest_sha256;
        job.certificate = checkpoint.chain;
        job.cache_count = checkpoint.count;
        job.cache_loader_usable = checkpoint.loader_usable;
        job.resume_validation = true;
    }
    Ok(())
}
