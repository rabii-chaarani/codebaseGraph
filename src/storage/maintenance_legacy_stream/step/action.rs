mod start;

pub(super) use start::InitialStream;

use crate::storage::maintenance_legacy_bootstrap::LegacyClosedVersion;
use crate::storage::maintenance_legacy_stream::{
    protocol::frame::record::LegacyStreamFrame, protocol::header::geometry::CURSOR_BYTES,
    protocol::header::kind::LegacyStreamKind, source::ActiveSourceSnapshot,
};

pub(crate) enum LegacyStreamAction {
    Start {
        cursor: [u8; CURSOR_BYTES],
        source: LegacyClosedVersion,
        context: [u8; 32],
        kind: LegacyStreamKind,
    },
    StartActive {
        cursor: [u8; CURSOR_BYTES],
        source: ActiveSourceSnapshot,
        context: [u8; 32],
    },
    BeginAppend(LegacyStreamFrame),
    FinishAppend(LegacyStreamFrame),
    Done,
    BeginReset,
    FinishReset,
}
