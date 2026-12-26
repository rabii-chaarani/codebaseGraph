mod association;
pub(super) mod chain;
mod checkpoint;
mod open;
mod prefix;
mod staging;

use crate::storage::maintenance::legacy::stream::protocol::state::StreamState;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};

pub(crate) struct LegacyStreamReplay<'a> {
    metadata: &'a PreparedPrivateMetadata,
    state: StreamState,
    memory: &'a CleanupMemory,
    _floor: MemoryReservation,
}
