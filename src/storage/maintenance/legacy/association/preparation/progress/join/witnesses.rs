use crate::storage::maintenance::legacy::association::{
    validation, CleanupMemory, LegacyAssociationPreparation, LegacyIssue, ReplayLegacyCertificates,
    Witnesses,
};

fn sources<'a>(
    job: &'a LegacyAssociationPreparation,
    certificates: &'a dyn ReplayLegacyCertificates,
    cancel: &'a dyn Fn() -> bool,
) -> Witnesses<'a> {
    Witnesses {
        database: &job.database,
        db_stamp: job.database_stamp,
        manifest: &job.manifest,
        manifest_stamp: job.manifest_stamp,
        root: &job.artifact_root,
        backup: job.backup,
        certificate: job.certificate,
        cache_count: job.cache_count,
        certificates,
        cancel,
    }
}

pub(super) fn join(
    job: &LegacyAssociationPreparation,
    certificates: &dyn ReplayLegacyCertificates,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<(), LegacyIssue> {
    let witnesses = sources(job, certificates, cancel);
    validation::join_selected_witnesses(&witnesses, memory, 256)?;
    Ok(())
}
