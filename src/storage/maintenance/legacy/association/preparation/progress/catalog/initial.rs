use crate::storage::maintenance::legacy::association::{
    file_digest, project_manifest, CleanupMemory, LegacyAssociationPreparation, LegacyIssue,
    LegacyProgress, ManifestCursor, ReferenceDomain, Stage,
};

pub(in super::super) fn prepare(
    job: &mut LegacyAssociationPreparation,
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<LegacyProgress, LegacyIssue> {
    job.files = project_manifest(&job.manifest, memory, cancel)?;
    job.manifest_sha256 = file_digest(&job.manifest, job.manifest_stamp, cancel)?;
    job.cursor = Some(ManifestCursor::new(&job.manifest, job.files, memory)?);
    super::super::native::recognize(job, memory, cancel)?;
    job.database_sha256 = file_digest(&job.database, job.database_stamp, cancel)?;
    job.current(domain, memory, cancel)?;
    job.stage = Stage::Caches;
    Ok(LegacyProgress::Pending)
}
