use crate::storage::locks::{FileIdentity, FixedFileStamp};
use crate::storage::maintenance::lifecycle::generations::inventory::leaf::GenerationLeaf;

use super::exclusion::LockedGeneration;

mod collect;
mod controls;
mod namespace;
mod payload;
mod perform;
mod receipts;

pub(super) struct BoundChecks<'a> {
    site: &'a LockedGeneration,
    leaf: GenerationLeaf,
    generation: [u8; 128],
    generation_len: u8,
    directory: FileIdentity,
    current: FixedFileStamp,
    receipts: [Option<FixedFileStamp>; 2],
    detached: Option<[u8; 73]>,
}
