use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_association::SelectedBackupAssociationState;
use crate::storage::maintenance_legacy_stream::association::{
    context::scope::AssociationScope, source::files::SourceFiles,
};

pub(super) fn check(
    scope: &AssociationScope<'_>,
    input: Option<SourceFiles>,
    state: &SelectedBackupAssociationState,
) -> Result<(), FixedControlError> {
    let Some((database, manifest, artifact)) = input else {
        return Ok(());
    };
    let Some(job) = state.job.as_ref() else {
        return Ok(());
    };
    if !job.source_matches(
        &database,
        &manifest,
        &artifact,
        scope.artifact_root_path,
        scope.repository_root,
        scope.expected,
    ) {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    Ok(())
}
