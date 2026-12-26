mod access;
mod checkpoint;
mod context;
mod from_record;
pub(super) mod phase;
mod source;

use crate::storage::locks::{FileIdentity, FixedFileStamp};
use crate::storage::maintenance::legacy::guard::LegacyPhase;

#[derive(Clone, Copy)]
pub(crate) struct LegacyClosedVersion {
    root: FileIdentity,
    state: FileIdentity,
    gate: FileIdentity,
    nonce: [u8; 32],
    version: u64,
    job: [u8; 32],
    phase: LegacyPhase,
    member: FileIdentity,
    database: Option<FixedFileStamp>,
    manifest: Option<FixedFileStamp>,
    cache: FileIdentity,
}
