use super::super::staging::{StagingIssue, StagingReplayEvent};
use super::{FileIdentity, Sequence, Sha256};
use sha2::Digest;

impl Sequence {
    pub(in crate::storage::maintenance::legacy::engine::staging_job::retire::membership) fn new(
        source_context: [u8; 32],
        root: FileIdentity,
    ) -> Self {
        Self {
            current: None,
            previous: [0; 255],
            previous_len: 0,
            source_context,
            root,
            digest: Sha256::new(),
            rows: 0,
            payloads: 0,
        }
    }

    pub(in crate::storage::maintenance::legacy::engine::staging_job::retire::membership) fn observe(
        &mut self,
        event: StagingReplayEvent,
        cancel: &dyn Fn() -> bool,
    ) -> Result<(), StagingIssue> {
        if cancel() {
            return Err(StagingIssue::Cancelled);
        }
        match event {
            StagingReplayEvent::Payload(certificate) => self.start(certificate),
            StagingReplayEvent::Row(row) => self
                .current
                .as_mut()
                .ok_or(StagingIssue::Unknown)?
                .accept(&row),
            StagingReplayEvent::EndPayload => self.finish(),
        }
    }
}
