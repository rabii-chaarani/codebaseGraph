use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::MemoryBox;
use crate::storage::maintenance_legacy_association::LegacyAssociationPreparation;
use crate::storage::maintenance_legacy_stream::association::{
    context::AssociationRequest, producer::association_error, source::files::SourceFiles,
};

#[inline(never)]
pub(super) fn box_job(
    request: &AssociationRequest<'_>,
    files: SourceFiles,
) -> Result<MemoryBox<LegacyAssociationPreparation>, FixedControlError> {
    let (database, manifest, artifact_root) = files;
    let mut job = LegacyAssociationPreparation::new(
        database,
        manifest,
        artifact_root,
        request.artifact_root_path,
        request.repository_root,
        request.expected.clone(),
        request.memory,
    )
    .map_err(association_error)?;
    if let Some(backup) = request.backup {
        job.select_backup_cache(backup.key(), backup.name())
            .map_err(association_error)?;
    }
    MemoryBox::new(job, request.memory).map_err(FixedControlError::Resource)
}
