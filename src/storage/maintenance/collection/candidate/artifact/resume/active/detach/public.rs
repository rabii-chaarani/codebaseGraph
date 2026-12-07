use super::super::super::super::super::{io, LeafAction};
use super::{Active, CandidateError, CandidateReport, Work};

impl Active<'_> {
    pub(super) fn prepare_detach(
        mut self,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        if self.resumed.probe.expected.counter() != self.resumed.leaf.source_epoch {
            return self.resumed.stale_intent().map(Some);
        }
        let payload = std::mem::replace(
            &mut self.handles.public,
            Err(std::io::ErrorKind::NotFound.into()),
        )
        .map_err(io)?;
        self.prepare_payload(payload, false, LeafAction::Detach, report)
    }
}
