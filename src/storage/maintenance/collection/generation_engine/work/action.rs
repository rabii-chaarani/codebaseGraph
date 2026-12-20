use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::collection::candidate::PreparedGenerationCompletion;
use crate::storage::maintenance::lifecycle::generations::leaf::PreparedGeneration;
use crate::storage::maintenance::lifecycle::generations::removal::PreparedGenerationRootRemoval;
use crate::storage::maintenance::lifecycle::generations::GENERATION_PROOF_BYTES;
use {
    crate::storage::maintenance::lifecycle::admission::PreparedControlUpdate,
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
};

pub(in super::super) enum Action {
    Metadata(MetadataAction),
    Leaf(LeafAction),
    Root(RootAction),
}

pub(in super::super) struct MetadataAction {
    pub(in super::super) metadata: MemoryBox<PreparedPrivateMetadata>,
    pub(in super::super) update: MemoryBox<PreparedControlUpdate>,
    pub(in super::super) append: Option<MemoryBox<[u8; GENERATION_PROOF_BYTES]>>,
    pub(in super::super) reset: bool,
}

pub(in super::super) struct LeafAction {
    pub(in super::super) prepared: MemoryBox<PreparedGeneration>,
    pub(in super::super) metadata: MemoryBox<PreparedPrivateMetadata>,
    pub(in super::super) update: MemoryBox<PreparedControlUpdate>,
    pub(in super::super) tombstone: [u8; 73],
    pub(in super::super) detached: bool,
}

pub(in super::super) struct RootAction {
    pub(in super::super) prepared: MemoryBox<PreparedGenerationRootRemoval>,
    pub(in super::super) metadata: MemoryBox<PreparedPrivateMetadata>,
    pub(in super::super) completion: PreparedGenerationCompletion,
}

impl From<RootAction> for Action {
    fn from(action: RootAction) -> Self {
        Self::Root(action)
    }
}
