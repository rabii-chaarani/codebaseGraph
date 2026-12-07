use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::collection::candidate::PreparedGenerationCompletion;
use crate::storage::maintenance::lifecycle::generations::leaf::PreparedGeneration;
use crate::storage::maintenance::lifecycle::generations::removal::PreparedGenerationRootRemoval;
use crate::storage::maintenance::lifecycle::generations::GENERATION_PROOF_BYTES;
use {
    crate::storage::maintenance::lifecycle::admission::PreparedControlUpdate,
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
};

pub(in crate::storage::maintenance::collection::generation_engine) enum Action {
    Metadata(MetadataAction),
    Leaf(LeafAction),
    Root(RootAction),
}

pub(in crate::storage::maintenance::collection::generation_engine) struct MetadataAction {
    pub(in crate::storage::maintenance::collection::generation_engine) metadata:
        MemoryBox<PreparedPrivateMetadata>,
    pub(in crate::storage::maintenance::collection::generation_engine) update:
        MemoryBox<PreparedControlUpdate>,
    pub(in crate::storage::maintenance::collection::generation_engine) append:
        Option<MemoryBox<[u8; GENERATION_PROOF_BYTES]>>,
    pub(in crate::storage::maintenance::collection::generation_engine) reset: bool,
}

pub(in crate::storage::maintenance::collection::generation_engine) struct LeafAction {
    pub(in crate::storage::maintenance::collection::generation_engine) prepared:
        MemoryBox<PreparedGeneration>,
    pub(in crate::storage::maintenance::collection::generation_engine) metadata:
        MemoryBox<PreparedPrivateMetadata>,
    pub(in crate::storage::maintenance::collection::generation_engine) update:
        MemoryBox<PreparedControlUpdate>,
    pub(in crate::storage::maintenance::collection::generation_engine) tombstone: [u8; 73],
    pub(in crate::storage::maintenance::collection::generation_engine) detached: bool,
}

pub(in crate::storage::maintenance::collection::generation_engine) struct RootAction {
    pub(in crate::storage::maintenance::collection::generation_engine) prepared:
        MemoryBox<PreparedGenerationRootRemoval>,
    pub(in crate::storage::maintenance::collection::generation_engine) metadata:
        MemoryBox<PreparedPrivateMetadata>,
    pub(in crate::storage::maintenance::collection::generation_engine) completion:
        PreparedGenerationCompletion,
}

impl From<RootAction> for Action {
    fn from(action: RootAction) -> Self {
        Self::Root(action)
    }
}
