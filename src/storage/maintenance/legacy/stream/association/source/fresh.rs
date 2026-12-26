mod closed;

use crate::storage::{
    locks::{FixedControlError, FixedControlProblem},
    maintenance::{
        collection::budget::CleanupMemory,
        legacy::stream::{
            association::{context::scope::AssociationScope, source::files::SourceFiles},
            source::{ActiveSourceSnapshot, StreamSource},
        },
    },
};

pub(super) fn observe(
    scope: &AssociationScope<'_>,
    files: &SourceFiles,
    memory: &CleanupMemory,
) -> Result<StreamSource, FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let (database, manifest, artifact_root) = files;
    if let Some(owner) = scope.owner {
        return closed::observe(owner, files, memory).map(StreamSource::Closed);
    }
    if scope.backup.is_none() {
        return Err(invalid());
    }
    Ok(StreamSource::Active(ActiveSourceSnapshot::observe(
        database,
        manifest,
        artifact_root,
        scope.domain,
        scope.expected,
        memory,
    )?))
}
