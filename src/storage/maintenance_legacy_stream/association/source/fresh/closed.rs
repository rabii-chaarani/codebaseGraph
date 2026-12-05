use crate::storage::locks::{
    FixedControlError, FixedControlKind, FixedControlProblem, FixedFileStamp,
};
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_bootstrap::{LegacyClosedVersion, LegacySourceOwner};
use crate::storage::maintenance_legacy_stream::association::source::files::SourceFiles;

pub(super) fn observe(
    owner: &LegacySourceOwner,
    files: &SourceFiles,
    memory: &CleanupMemory,
) -> Result<LegacyClosedVersion, FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    if !owner.is_current(memory)? {
        return Err(invalid());
    }
    let (database, manifest, artifact_root) = files;
    let original = owner.closed_version();
    if original.database_stamp() != Some(FixedFileStamp::capture(database, FixedControlKind::File)?)
        || original.manifest_stamp()
            != Some(FixedFileStamp::capture(manifest, FixedControlKind::File)?)
        || original.cache_identity() != artifact_root.identity()
    {
        return Err(invalid());
    }
    Ok(original)
}
