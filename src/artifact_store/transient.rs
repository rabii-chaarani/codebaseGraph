use super::envelope::{load_partition_file, ArtifactExpectations};
use crate::error::NativeError;
use crate::partition_builder::GraphPartition;
use std::fs::File;
use std::path::PathBuf;

/// An actual create_new owner for one per-run rebuild copy. It never adopts a
/// canonical cache entry or grants reference/DB/cleanup authority. Files are
/// closed between planning and staging; only fixed creator facts are retained.
pub(crate) struct TransientPartition {
    pub(super) path: PathBuf,
    parent: crate::storage::locks::FileIdentity,
    identity: crate::storage::locks::FileIdentity,
    nonce: Option<[u8; 32]>,
    stamp: Option<crate::storage::locks::FixedFileStamp>,
    key: String,
}
mod access;

mod cleanup;
mod create;
mod nonce;
mod open;
mod persist;
#[cfg(test)]
#[test]
fn fallback_path_uses_the_full_nonce() {
    let root = std::path::Path::new("work");
    assert_eq!(
        create::temporary_path(root, &[0xaf; 32]),
        root.join(format!(".partition-fallback-{}.json", "af".repeat(32)))
    );
}
