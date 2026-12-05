use super::{LegacyStreamAction, MemoryBox};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_bootstrap::LegacyClosedVersion;
use crate::storage::maintenance_legacy_stream::protocol::header::{
    geometry::CURSOR_BYTES,
    identity::{self, StreamIdentity},
};

pub(crate) struct InitialStream {
    pub(in crate::storage::maintenance_legacy_stream::step) cursor: [u8; CURSOR_BYTES],
    pub(in crate::storage::maintenance_legacy_stream::step) identity: StreamIdentity,
}

impl LegacyStreamAction {
    pub(crate) fn start_staging(
        cursor: [u8; CURSOR_BYTES],
        source: LegacyClosedVersion,
        memory: &CleanupMemory,
    ) -> Result<Self, FixedControlError> {
        Self::start(cursor, identity::staging(source), memory)
    }

    pub(in crate::storage::maintenance_legacy_stream) fn start(
        cursor: [u8; CURSOR_BYTES],
        identity: StreamIdentity,
        memory: &CleanupMemory,
    ) -> Result<Self, FixedControlError> {
        MemoryBox::new(InitialStream { cursor, identity }, memory)
            .map(Self::Start)
            .map_err(FixedControlError::Resource)
    }

    pub(in crate::storage::maintenance_legacy_stream::step) fn initial(
        &self,
    ) -> Option<&InitialStream> {
        match self {
            Self::Start(initial) => Some(initial),
            _ => None,
        }
    }
}
