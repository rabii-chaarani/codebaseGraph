use super::super::super::super::StagingPayloadCertificate;
use super::super::super::segment::Segment;
use super::{Replay, StagingIssue, StagingRowWitness};

impl Replay<'_> {
    pub(super) fn begin(
        &mut self,
        certificate: StagingPayloadCertificate,
    ) -> Result<(), StagingIssue> {
        if self.active.is_some() {
            return Err(StagingIssue::Unknown);
        }
        self.chunks
            .check_payload(&certificate, self.root, self.context)?;
        let segment = Segment::open(certificate, self.root)?;
        self.chunks.record_payload(&segment);
        self.active = Some(segment);
        Ok(())
    }

    pub(super) fn row(
        &mut self,
        row: StagingRowWitness,
        emit: &mut dyn FnMut(&StagingRowWitness) -> Result<(), StagingIssue>,
    ) -> Result<(), StagingIssue> {
        let active = self.active.as_mut().ok_or(StagingIssue::Unknown)?;
        active.row(row, &mut self.chunks, self.root, self.memory, emit)
    }

    pub(super) fn end(&mut self) -> Result<(), StagingIssue> {
        let finished = self.active.take().ok_or(StagingIssue::Unknown)?;
        finished.finish(self.root, &mut self.account)
    }
}
