mod advance;
mod match_seal;
mod summary;

use super::chain::Chain;
use crate::storage::locks::FileIdentity;
use sha2::Sha256;

pub(super) struct Sequence {
    pub(super) current: Option<Chain>,
    pub(super) previous: [u8; 255],
    pub(super) previous_len: usize,
    pub(super) source_context: [u8; 32],
    pub(super) root: FileIdentity,
    digest: Sha256,
    rows: u64,
    payloads: u64,
}
