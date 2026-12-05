use super::{LegacyFrameKind, Phase, StreamIntent};
use crate::storage::maintenance_legacy_stream::protocol::frame::view::link::FrameLink;

impl StreamIntent {
    pub(in crate::storage::maintenance_legacy_stream) fn start() -> Self {
        Self {
            phase: Phase::Running,
            kind: LegacyFrameKind::CacheCertificate,
            len: 0,
            digest: [0; 32],
        }
    }

    pub(in crate::storage::maintenance_legacy_stream) fn resume(&mut self) {
        self.phase = Phase::Running;
    }

    pub(in crate::storage::maintenance_legacy_stream) fn begin(
        &mut self,
        kind: LegacyFrameKind,
        link: FrameLink,
    ) {
        self.phase = Phase::AppendIntent;
        self.kind = kind;
        self.len = link.length;
        self.digest = link.digest;
    }

    pub(in crate::storage::maintenance_legacy_stream) fn clear_pending(&mut self) {
        self.len = 0;
        self.digest = [0; 32];
    }

    pub(in crate::storage::maintenance_legacy_stream) fn await_checkpoint(&mut self) {
        self.phase = Phase::AwaitCheckpoint;
    }

    pub(in crate::storage::maintenance_legacy_stream) fn begin_reset(&mut self) {
        self.phase = Phase::ResetIntent;
    }
}
