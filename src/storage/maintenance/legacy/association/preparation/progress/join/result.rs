use crate::storage::maintenance::legacy::association::{
    CleanupMemory, LegacyAssociation, LegacyAssociationPreparation, LegacyIssue,
};

pub(super) fn prepare(
    job: &LegacyAssociationPreparation,
    backup_loader_usable: Option<bool>,
    memory: &CleanupMemory,
) -> Result<LegacyAssociation, LegacyIssue> {
    Ok(LegacyAssociation {
        database: job.database_stamp,
        manifest: job.manifest_stamp,
        artifact_root: job.artifact_root.identity(),
        backup: job.backup,
        backup_loader_usable,
        expected: job.expected.clone(),
        cache_certificate: job.certificate,
        #[cfg(test)]
        cache_count: job.cache_count,
        #[cfg(test)]
        cache_loader_usable: job.cache_loader_usable,
        _floor: memory.reserve(std::mem::size_of::<LegacyAssociation>())?,
    })
}
