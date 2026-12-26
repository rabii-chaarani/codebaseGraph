use super::{FrameFingerprint, Phase, StreamIntent};

impl StreamIntent {
    pub(in crate::storage::maintenance::legacy::stream) fn pending(&self) -> bool {
        self.phase == Phase::AppendIntent
    }
    pub(in crate::storage::maintenance::legacy::stream) fn pending_frame(
        &self,
    ) -> Option<FrameFingerprint> {
        self.pending().then_some(self.frame)
    }
    pub(in crate::storage::maintenance::legacy::stream) fn done(&self) -> bool {
        self.phase == Phase::Done
    }
    pub(in crate::storage::maintenance::legacy::stream) fn running(&self) -> bool {
        self.phase == Phase::Running
    }
    pub(in crate::storage::maintenance::legacy::stream) fn awaiting(&self) -> bool {
        self.phase == Phase::AwaitCheckpoint
    }
    pub(in crate::storage::maintenance::legacy::stream) fn resetting(&self) -> bool {
        self.phase == Phase::ResetIntent
    }
}
