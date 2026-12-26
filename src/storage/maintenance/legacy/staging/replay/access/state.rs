mod start;

use super::super::{account::Account, chunk::Chunks, segment::Segment};
use super::{CleanupMemory, RootedDirectory};

pub(super) struct Replay<'a> {
    pub(super) root: &'a RootedDirectory,
    pub(super) context: [u8; 32],
    pub(super) memory: &'a CleanupMemory,
    pub(super) account: Account,
    pub(super) active: Option<Segment>,
    pub(super) chunks: Chunks,
}
