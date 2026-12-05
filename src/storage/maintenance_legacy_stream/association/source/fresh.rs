mod closed;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_stream::association::context::AssociationRequest;
use crate::storage::maintenance_legacy_stream::association::source::files::SourceFiles;
use crate::storage::maintenance_legacy_stream::source::{ActiveSourceSnapshot, StreamSource};

pub(super) fn observe(
    request: &AssociationRequest<'_>,
    files: &SourceFiles,
) -> Result<StreamSource, FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let (database, manifest, artifact_root) = files;
    if let Some(owner) = request.owner {
        return closed::observe(owner, files, request.memory).map(StreamSource::Closed);
    }
    if request.backup.is_none() {
        return Err(invalid());
    }
    Ok(StreamSource::Active(ActiveSourceSnapshot::observe(
        database,
        manifest,
        artifact_root,
        request.domain,
        request.expected,
        request.memory,
    )?))
}
