use crate::storage::maintenance::legacy::association::{
    CleanupMemory, LegacyAssociationPreparation, LegacyIssue, LegacyProgress, ReferenceDomain,
    ReplayLegacyCertificates, Stage,
};

mod backup;
mod result;
mod witnesses;

pub(super) fn prepare(
    job: &mut LegacyAssociationPreparation,
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    certificates: &dyn ReplayLegacyCertificates,
) -> Result<LegacyProgress, LegacyIssue> {
    let backup_loader_usable = backup::loader_usable(job.backup, certificates, memory)?;
    witnesses::join(job, certificates, memory, cancel)?;
    job.current(domain, memory, cancel)?;
    job.stage = Stage::Done;
    Ok(LegacyProgress::Complete(result::prepare(
        job,
        backup_loader_usable,
        memory,
    )?))
}
