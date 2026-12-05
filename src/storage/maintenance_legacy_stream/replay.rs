mod association;
pub(super) mod chain;
mod checkpoint;
mod open;
mod prefix;
mod staging;

use crate::storage::maintenance_admission::PreparedPrivateMetadata;
use crate::storage::maintenance_budget::{CleanupMemory, MemoryReservation};
use crate::storage::maintenance_legacy_stream::protocol::header::record::LegacyStreamHeader;

pub(crate) struct LegacyStreamReplay<'a> {
    metadata: &'a PreparedPrivateMetadata,
    header: LegacyStreamHeader,
    memory: &'a CleanupMemory,
    _floor: MemoryReservation,
}
