use super::{FrameFingerprint, Phase, StreamIntent};
use crate::storage::maintenance::legacy::stream::protocol::frame::fingerprint;

impl StreamIntent {
    pub(in crate::storage::maintenance::legacy::stream) fn start() -> Self {
        Self {
            phase: Phase::Running,
            frame: fingerprint::before_append(),
        }
    }

    pub(in crate::storage::maintenance::legacy::stream) fn resume(&mut self) {
        self.phase = Phase::Running;
    }

    pub(in crate::storage::maintenance::legacy::stream) fn begin(
        &mut self,
        frame: FrameFingerprint,
    ) {
        self.phase = Phase::AppendIntent;
        self.frame = frame;
    }

    pub(in crate::storage::maintenance::legacy::stream) fn clear_pending(&mut self) {
        self.frame.len = 0;
        self.frame.digest = [0; 32];
    }

    pub(in crate::storage::maintenance::legacy::stream) fn await_checkpoint(&mut self) {
        self.phase = Phase::AwaitCheckpoint;
    }

    pub(in crate::storage::maintenance::legacy::stream) fn begin_reset(&mut self) {
        self.phase = Phase::ResetIntent;
    }

    pub(in crate::storage::maintenance::legacy::stream) fn restore_association_done(&mut self) {
        self.phase = Phase::Done;
        self.frame = fingerprint::after_association();
    }
}
