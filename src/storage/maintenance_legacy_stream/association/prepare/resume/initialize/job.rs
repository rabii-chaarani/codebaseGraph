mod new;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_budget::MemoryBox;
use crate::storage::maintenance_legacy_association::{
    LegacyAssociationPreparation, LegacyCheckpoint,
};
use crate::storage::maintenance_legacy_stream::association::{
    context::AssociationRequest, producer::association_error, source::files::SourceFiles,
};

#[inline(never)]
pub(super) fn box_job(
    request: &AssociationRequest<'_>,
    files: SourceFiles,
    checkpoint: Option<&[u8]>,
) -> Result<MemoryBox<LegacyAssociationPreparation>, FixedControlError> {
    let Some(bytes) = checkpoint else {
        return new::box_job(request, files);
    };
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let (database, manifest, artifact_root) = files;
    let checkpoint = LegacyCheckpoint::decode(bytes.try_into().map_err(|_| invalid())?)
        .map_err(association_error)?;
    let job = LegacyAssociationPreparation::restore(
        database,
        manifest,
        artifact_root,
        request.artifact_root_path,
        request.repository_root,
        checkpoint,
        request.memory,
    )
    .map_err(association_error)?;
    MemoryBox::new(job, request.memory).map_err(FixedControlError::Resource)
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
