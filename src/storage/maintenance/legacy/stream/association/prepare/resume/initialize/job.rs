mod new;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::legacy::association::LegacyAssociationPreparation,
    crate::storage::maintenance::legacy::association::LegacyCheckpoint,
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
    checkpoint: Option<&[u8]>,
    memory: &CleanupMemory,
) -> Result<MemoryBox<LegacyAssociationPreparation>, FixedControlError> {
    let Some(bytes) = checkpoint else {
        return new::box_job(scope, files, memory);
    };
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let (database, manifest, artifact_root) = files;
    let checkpoint = LegacyCheckpoint::decode(bytes.try_into().map_err(|_| invalid())?)
        .map_err(association_error)?;
    let job = LegacyAssociationPreparation::restore(
        database,
        manifest,
        artifact_root,
        scope.artifact_root_path,
        scope.repository_root,
        checkpoint,
        memory,
    )
    .map_err(association_error)?;
    MemoryBox::new(job, memory).map_err(FixedControlError::Resource)
}

pub(super) fn require_context(
    job: &LegacyAssociationPreparation,
    expected: Option<[u8; 32]>,
) -> Result<[u8; 32], FixedControlError> {
    let context = job
        .checkpoint()
        .map_err(association_error)?
        .context_digest();
    if expected.is_some_and(|expected| expected != context) {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    Ok(context)
}
