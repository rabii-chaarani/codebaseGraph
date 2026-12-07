use super::super::RootOriginBinding;
use super::state::PreparedPrivateMetadata;
use crate::storage::maintenance::lifecycle::controls::SLOT_BYTES;
use crate::storage::maintenance::lifecycle::controls::{CommitFact, RecoveryStep};

impl PreparedPrivateMetadata {
    pub(crate) fn origin_scope(&self) -> RootOriginBinding {
        self.origin
    }
    pub(crate) fn committed(&self) -> Option<CommitFact> {
        self.committed
    }
    pub(crate) fn recovery(&self) -> RecoveryStep {
        self.recovery
    }
    pub(crate) fn stream_len(&self) -> u64 {
        self.stream.stamp.unwrap().len()
    }
    pub(crate) fn payload(&self) -> Option<&[u8]> {
        let commit = self.committed?;
        let begin = commit.active * SLOT_BYTES;
        let slot = &self.images.as_slice()[begin..begin + SLOT_BYTES];
        let len = u64::from_le_bytes(slot[48..56].try_into().ok()?) as usize;
        slot.get(56..56 + len)
    }
}
