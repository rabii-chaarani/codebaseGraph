use super::{FrameFingerprint, Phase, StreamIntent};

impl StreamIntent {
    pub(in crate::storage::maintenance_legacy_stream) fn pending(&self) -> bool {
        self.phase == Phase::AppendIntent
    }
    pub(in crate::storage::maintenance_legacy_stream) fn pending_frame(
        &self,
    ) -> Option<FrameFingerprint> {
        self.pending().then_some(self.frame)
    }
    pub(in crate::storage::maintenance_legacy_stream) fn done(&self) -> bool {
        self.phase == Phase::Done
    }
    pub(in crate::storage::maintenance_legacy_stream) fn running(&self) -> bool {
        self.phase == Phase::Running
    }
    pub(in crate::storage::maintenance_legacy_stream) fn awaiting(&self) -> bool {
        self.phase == Phase::AwaitCheckpoint
    }
    pub(in crate::storage::maintenance_legacy_stream) fn resetting(&self) -> bool {
        self.phase == Phase::ResetIntent
    }
}
