use crate::storage::maintenance::legacy::association::{
    file_digest, project_manifest, CleanupMemory, LegacyAssociationPreparation, LegacyIssue,
    LegacyProgress, ReferenceDomain,
};

pub(in super::super) fn verify(
    job: &mut LegacyAssociationPreparation,
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<LegacyProgress, LegacyIssue> {
    super::super::native::recognize(job, memory, cancel)?;
    if file_digest(&job.database, job.database_stamp, cancel)? != job.database_sha256
        || file_digest(&job.manifest, job.manifest_stamp, cancel)? != job.manifest_sha256
        || project_manifest(&job.manifest, memory, cancel)? != job.files
    {
        return Err(LegacyIssue::Changed);
    }
    job.current(domain, memory, cancel)?;
    job.resume_validation = false;
    Ok(LegacyProgress::Pending)
}
