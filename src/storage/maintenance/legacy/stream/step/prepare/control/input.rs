mod authentication;

use crate::storage::maintenance::{
    collection::budget::{CleanupMemory, MemoryBox, MemoryReservation},
    lifecycle::{
        admission::{PreparedPrivateMetadata, RootOriginBinding},
        controls::CommitFact,
    },
};

pub(in crate::storage::maintenance::legacy::stream::step::prepare) struct Input<'a> {
    pub(in crate::storage::maintenance::legacy::stream::step::prepare) metadata:
        MemoryBox<PreparedPrivateMetadata>,
    pub(in crate::storage::maintenance::legacy::stream::step::prepare) scope: &'a RootOriginBinding,
    pub(in crate::storage::maintenance::legacy::stream::step::prepare) before: CommitFact,
    pub(in crate::storage::maintenance::legacy::stream::step::prepare) floor: MemoryReservation,
    pub(in crate::storage::maintenance::legacy::stream::step::prepare) memory: &'a CleanupMemory,
}
