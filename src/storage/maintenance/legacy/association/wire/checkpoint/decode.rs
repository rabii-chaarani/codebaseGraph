use super::{LegacyCheckpoint, LegacyIssue, LEGACY_CHECKPOINT_BYTES};
use crate::storage::maintenance::legacy::association::wire::integer::get_id;

mod backup;
mod header;
mod progress;
mod source;

impl LegacyCheckpoint {
    pub(crate) fn decode(bytes: &[u8; LEGACY_CHECKPOINT_BYTES]) -> Result<Self, LegacyIssue> {
        header::verify(bytes)?;
        let source = source::read(bytes)?;
        let progress = progress::read(bytes, source.manifest.len())?;
        let backup = backup::read(bytes)?;
        Ok(Self {
            expected: source.expected,
            database: source.database,
            manifest: source.manifest,
            backup,
            cache_root: get_id(&bytes[688..704]),
            repository_identity: get_id(&bytes[880..896]),
            context: bytes[704..736].try_into().unwrap(),
            files: progress.files,
            next: progress.next,
            previous: progress.previous,
            count: progress.count,
            chain: bytes[784..816].try_into().unwrap(),
            database_sha256: bytes[816..848].try_into().unwrap(),
            manifest_sha256: bytes[848..880].try_into().unwrap(),
            loader_usable: bytes[9] == 1,
            stage: progress.stage,
        })
    }
}
