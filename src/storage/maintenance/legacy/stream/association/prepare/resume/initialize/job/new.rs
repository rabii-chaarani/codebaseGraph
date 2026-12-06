use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::association::LegacyAssociationPreparation;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::legacy::stream::association::context::scope::AssociationScope,
    crate::storage::maintenance::legacy::stream::association::producer::association_error,
    crate::storage::maintenance::legacy::stream::association::source::files::SourceFiles,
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
