use super::LegacyStreamAction;
use crate::storage::maintenance_legacy_bootstrap::LegacyClosedVersion;
use crate::storage::maintenance_legacy_stream::protocol::header::{
    geometry::CURSOR_BYTES,
    identity::{self, StreamIdentity},
};

#[derive(Clone, Copy)]
pub(crate) struct InitialStream {
    pub(in crate::storage::maintenance_legacy_stream::step) cursor: [u8; CURSOR_BYTES],
    pub(in crate::storage::maintenance_legacy_stream::step) identity: StreamIdentity,
}

impl LegacyStreamAction {
    pub(crate) fn start_staging(cursor: [u8; CURSOR_BYTES], source: LegacyClosedVersion) -> Self {
        Self::start(cursor, identity::staging(source))
    }

    pub(in crate::storage::maintenance_legacy_stream) fn start(
        cursor: [u8; CURSOR_BYTES],
        identity: StreamIdentity,
    ) -> Self {
        Self::Start(InitialStream { cursor, identity })
    }

    pub(in crate::storage::maintenance_legacy_stream::step) fn initial(
        &self,
    ) -> Option<InitialStream> {
        match self {
            Self::Start(initial) => Some(*initial),
            _ => None,
        }
    }
}
