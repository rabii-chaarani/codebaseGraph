mod status;
mod transition;

use super::phase::Phase;
use crate::storage::maintenance::legacy::stream::protocol::frame::fingerprint::FrameFingerprint;

#[derive(Clone, Copy)]
pub(in crate::storage::maintenance::legacy::stream) struct StreamIntent {
    pub(in crate::storage::maintenance::legacy::stream) phase: Phase,
    pub(in crate::storage::maintenance::legacy::stream) frame: FrameFingerprint,
}
