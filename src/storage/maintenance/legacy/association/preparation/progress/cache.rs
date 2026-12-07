use crate::storage::maintenance::legacy::association::{
    CleanupMemory, LegacyAssociationPreparation, LegacyIssue, LegacyProgress, ReferenceDomain,
    Stage,
};

mod check;

pub(super) fn prepare(
    job: &mut LegacyAssociationPreparation,
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<LegacyProgress, LegacyIssue> {
    let cursor = job.cursor.as_mut().ok_or(LegacyIssue::Unknown)?;
    let Some(record) = cursor.next(&job.manifest, memory, cancel)? else {
        if job.cache_count == 0 {
            return Err(LegacyIssue::Unknown);
        }
        job.stage = Stage::Join;
        return Ok(LegacyProgress::Pending);
    };
    let certificate = check::prepare(job, record, domain, memory, cancel)?;
    job.pending = Some(certificate);
    Ok(LegacyProgress::CacheValidated(certificate))
}
