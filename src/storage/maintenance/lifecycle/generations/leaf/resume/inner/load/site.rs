use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::lifecycle::generations::inventory::leaf::GenerationLeaf;
use crate::storage::maintenance::lifecycle::generations::proof::BoundProof;

mod observe;
mod proof;

pub(super) use observe::observe;

pub(super) struct Observation<'a> {
    pub(super) proof: BoundProof<'a>,
    _root: RootedDirectory,
    _directory: RootedDirectory,
    pub(super) leaf: GenerationLeaf,
    pub(super) current: FixedFileStamp,
    pub(super) receipts: [Option<FixedFileStamp>; 2],
}
