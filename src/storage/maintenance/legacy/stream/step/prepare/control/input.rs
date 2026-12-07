mod authentication;

use crate::storage::maintenance::lifecycle::controls::CommitFact;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};
use {
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
    crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
};

pub(in crate::storage::maintenance::legacy::stream::step::prepare) struct Input<'a> {
    pub(in crate::storage::maintenance::legacy::stream::step::prepare) metadata:
        MemoryBox<PreparedPrivateMetadata>,
    pub(in crate::storage::maintenance::legacy::stream::step::prepare) scope: &'a RootOriginBinding,
    pub(in crate::storage::maintenance::legacy::stream::step::prepare) before: CommitFact,
    pub(in crate::storage::maintenance::legacy::stream::step::prepare) floor: MemoryReservation,
    pub(in crate::storage::maintenance::legacy::stream::step::prepare) memory: &'a CleanupMemory,
}
