use super::{LegacyStreamAction, MemoryBox};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion;
use {
    crate::storage::maintenance::legacy::stream::protocol::header::geometry::CURSOR_BYTES,
    crate::storage::maintenance::legacy::stream::protocol::header::identity,
    crate::storage::maintenance::legacy::stream::protocol::header::identity::StreamIdentity,
};

pub(crate) struct InitialStream {
    pub(in crate::storage::maintenance::legacy::stream::step) cursor: [u8; CURSOR_BYTES],
    pub(in crate::storage::maintenance::legacy::stream::step) identity: StreamIdentity,
}

impl LegacyStreamAction {
    pub(crate) fn start_staging(
        cursor: [u8; CURSOR_BYTES],
        source: LegacyClosedVersion,
        memory: &CleanupMemory,
    ) -> Result<Self, FixedControlError> {
        Self::start(cursor, identity::staging(source), memory)
    }

    pub(in crate::storage::maintenance::legacy::stream) fn start(
        cursor: [u8; CURSOR_BYTES],
        identity: StreamIdentity,
        memory: &CleanupMemory,
    ) -> Result<Self, FixedControlError> {
        MemoryBox::new(InitialStream { cursor, identity }, memory)
            .map(Self::Start)
            .map_err(FixedControlError::Resource)
    }

    pub(in crate::storage::maintenance::legacy::stream::step) fn initial(
        &self,
    ) -> Option<&InitialStream> {
        match self {
            Self::Start(initial) => Some(initial),
            _ => None,
        }
    }
}
