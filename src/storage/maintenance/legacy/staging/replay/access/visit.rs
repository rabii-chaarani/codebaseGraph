use super::super::StagingReplayEvent;
use super::{Replay, StagingIssue, StagingRowWitness};

impl Replay<'_> {
    pub(super) fn visit(
        &mut self,
        event: StagingReplayEvent,
        cancel: &dyn Fn() -> bool,
        emit: &mut dyn FnMut(&StagingRowWitness) -> Result<(), StagingIssue>,
    ) -> Result<(), StagingIssue> {
        if cancel() {
            return Err(StagingIssue::Cancelled);
        }
        match event {
            StagingReplayEvent::Payload(certificate) => self.begin(certificate),
            StagingReplayEvent::Row(row) => self.row(row, emit),
            StagingReplayEvent::EndPayload => self.end(),
        }
    }
}

mod events;
