mod decode;
mod encode;

use super::super::StagingProfile;
use crate::storage::locks::{FileIdentity, FixedFileStamp};
use crate::storage::maintenance::inspection::validation::Span;

pub(crate) const STAGING_ROW_BYTES: usize = 768;
/// Self-contained locator: no borrowed file cursor or unbounded FD registry.
/// These rows are not replayable until their complete payload certificate and
/// matching witness-chain digest have been durably committed by the caller.
#[derive(Clone, Copy)]
pub(crate) struct StagingRowWitness {
    pub(crate) profile: StagingProfile,
    pub(crate) parent: FileIdentity,
    pub(crate) name: [u8; 255],
    pub(crate) name_len: u8,
    pub(crate) stamp: FixedFileStamp,
    pub(crate) ordinal: u64,
    /// JSON: id,label,kind,path,canonical,source,target,content_hash.
    /// CSV: from_id,to_id,role, then empty spans. CSV spans are raw ASCII.
    pub(crate) fields: [Span; 8],
}
