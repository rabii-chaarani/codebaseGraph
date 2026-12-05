use crate::storage::maintenance_admission::{PreparedControlUpdate, PreparedPrivateMetadata};
use crate::storage::maintenance_budget::MemoryBox;
use crate::storage::maintenance_candidate::PreparedGenerationCompletion;
use crate::storage::maintenance_generations::leaf::PreparedGeneration;
use crate::storage::maintenance_generations::removal::PreparedGenerationRootRemoval;
use crate::storage::maintenance_generations::GENERATION_PROOF_BYTES;

pub(in crate::storage::maintenance_generation_engine) enum Action {
    Metadata(MetadataAction),
    Leaf(LeafAction),
    Root(RootAction),
}

pub(in crate::storage::maintenance_generation_engine) struct MetadataAction {
    pub(in crate::storage::maintenance_generation_engine) metadata:
        MemoryBox<PreparedPrivateMetadata>,
    pub(in crate::storage::maintenance_generation_engine) update: MemoryBox<PreparedControlUpdate>,
    pub(in crate::storage::maintenance_generation_engine) append:
        Option<MemoryBox<[u8; GENERATION_PROOF_BYTES]>>,
    pub(in crate::storage::maintenance_generation_engine) reset: bool,
}

pub(in crate::storage::maintenance_generation_engine) struct LeafAction {
    pub(in crate::storage::maintenance_generation_engine) prepared: MemoryBox<PreparedGeneration>,
    pub(in crate::storage::maintenance_generation_engine) metadata:
        MemoryBox<PreparedPrivateMetadata>,
    pub(in crate::storage::maintenance_generation_engine) update: MemoryBox<PreparedControlUpdate>,
    pub(in crate::storage::maintenance_generation_engine) tombstone: [u8; 73],
    pub(in crate::storage::maintenance_generation_engine) detached: bool,
}

pub(in crate::storage::maintenance_generation_engine) struct RootAction {
    pub(in crate::storage::maintenance_generation_engine) prepared:
        MemoryBox<PreparedGenerationRootRemoval>,
    pub(in crate::storage::maintenance_generation_engine) metadata:
        MemoryBox<PreparedPrivateMetadata>,
    pub(in crate::storage::maintenance_generation_engine) completion: PreparedGenerationCompletion,
}

impl From<RootAction> for Action {
    fn from(action: RootAction) -> Self {
        Self::Root(action)
    }
}
