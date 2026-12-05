mod association;
pub(super) mod chain;
mod checkpoint;
mod open;
mod prefix;
mod staging;

use crate::storage::maintenance_admission::PreparedPrivateMetadata;
use crate::storage::maintenance_budget::{CleanupMemory, MemoryReservation};
use crate::storage::maintenance_legacy_stream::protocol::state::StreamState;

pub(crate) struct LegacyStreamReplay<'a> {
    metadata: &'a PreparedPrivateMetadata,
    state: StreamState,
    memory: &'a CleanupMemory,
    _floor: MemoryReservation,
}
