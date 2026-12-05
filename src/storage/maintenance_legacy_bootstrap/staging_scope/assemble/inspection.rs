use super::PinnedDirectories;
use crate::storage::locks::{
    FileIdentity, FixedControlError, FixedControlKind as Kind, FixedFileStamp,
};
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_legacy_bootstrap::PreparedSourceObservation;
use std::path::PathBuf;

pub(super) struct InspectedDirectories {
    pub(super) observation: Option<MemoryBox<PreparedSourceObservation>>,
    pub(super) root: FixedFileStamp,
    pub(super) staging: FixedFileStamp,
    pub(super) repository: FileIdentity,
}

pub(super) fn capture(
    dirs: &PinnedDirectories<'_>,
    paths: &[PathBuf; 3],
    memory: &CleanupMemory,
) -> Result<InspectedDirectories, FixedControlError> {
    let observation = PreparedSourceObservation::read(dirs.root_path, paths, None, memory)?;
    Ok(InspectedDirectories {
        observation,
        root: FixedFileStamp::capture(&dirs.root, Kind::Directory)?,
        staging: FixedFileStamp::capture(&dirs.staging, Kind::Directory)?,
        repository: FixedFileStamp::capture(&dirs.repository, Kind::Directory)?.identity(),
    })
}
