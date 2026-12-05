mod authentication;

use crate::storage::maintenance_admission::{PreparedPrivateMetadata, RootOriginBinding};
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox, MemoryReservation};
use crate::storage::maintenance_controls::CommitFact;

pub(in crate::storage::maintenance_legacy_stream::step::prepare) struct Input<'a> {
    pub(in crate::storage::maintenance_legacy_stream::step::prepare) metadata:
        MemoryBox<PreparedPrivateMetadata>,
    pub(in crate::storage::maintenance_legacy_stream::step::prepare) scope: &'a RootOriginBinding,
    pub(in crate::storage::maintenance_legacy_stream::step::prepare) before: CommitFact,
    pub(in crate::storage::maintenance_legacy_stream::step::prepare) floor: MemoryReservation,
    pub(in crate::storage::maintenance_legacy_stream::step::prepare) memory: &'a CleanupMemory,
}
