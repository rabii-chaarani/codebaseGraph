mod capture;
mod checkpoint;
mod wire;

use crate::storage::locks::{FileIdentity, FixedFileStamp};

/// Physical identities and a stable reference-epoch fingerprint for a source
/// that is still in active use. A snapshot carries no exclusion authority.
#[derive(Clone, Copy)]
pub(crate) struct ActiveSourceSnapshot {
    pub(super) database: FixedFileStamp,
    pub(super) manifest: FixedFileStamp,
    pub(super) cache: FileIdentity,
    pub(super) epoch: [u8; 32],
}
