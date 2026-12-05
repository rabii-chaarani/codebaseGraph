mod status;
mod transition;

use super::phase::Phase;
use crate::storage::maintenance_legacy_stream::protocol::frame::kind::LegacyFrameKind;

#[derive(Clone, Copy)]
pub(in crate::storage::maintenance_legacy_stream) struct StreamIntent {
    pub(in crate::storage::maintenance_legacy_stream) phase: Phase,
    pub(in crate::storage::maintenance_legacy_stream) kind: LegacyFrameKind,
    pub(in crate::storage::maintenance_legacy_stream) len: u64,
    pub(in crate::storage::maintenance_legacy_stream) digest: [u8; 32],
}
