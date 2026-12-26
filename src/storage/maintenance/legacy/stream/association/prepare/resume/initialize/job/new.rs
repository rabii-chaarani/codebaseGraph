use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        legacy::{
            association::LegacyAssociationPreparation,
            stream::association::{
                context::scope::AssociationScope, producer::association_error,
                source::files::SourceFiles,
            },
        },
    },
};

#[inline(never)]
pub(super) fn box_job(
    scope: &AssociationScope<'_>,
    files: SourceFiles,
    memory: &CleanupMemory,
) -> Result<MemoryBox<LegacyAssociationPreparation>, FixedControlError> {
    let (database, manifest, artifact_root) = files;
    let mut job = LegacyAssociationPreparation::new(
        database,
        manifest,
        artifact_root,
        scope.artifact_root_path,
        scope.repository_root,
        scope.expected.clone(),
        memory,
    )
    .map_err(association_error)?;
    if let Some(backup) = scope.backup {
        job.select_backup_cache(backup.key(), backup.name())
            .map_err(association_error)?;
    }
    MemoryBox::new(job, memory).map_err(FixedControlError::Resource)
}
