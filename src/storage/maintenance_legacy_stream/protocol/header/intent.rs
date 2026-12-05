mod status;
mod transition;

use super::phase::Phase;
use crate::storage::maintenance_legacy_stream::protocol::frame::fingerprint::FrameFingerprint;

#[derive(Clone, Copy)]
pub(in crate::storage::maintenance_legacy_stream) struct StreamIntent {
    pub(in crate::storage::maintenance_legacy_stream) phase: Phase,
    pub(in crate::storage::maintenance_legacy_stream) frame: FrameFingerprint,
}
