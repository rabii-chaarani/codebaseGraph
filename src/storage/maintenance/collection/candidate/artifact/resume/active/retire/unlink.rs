use super::super::super::super::super::{absent, io, LeafAction};
use super::super::Active;
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport, Work};
use crate::storage::maintenance::collection::journal::RetirementStage;

impl Active<'_> {
    pub(in crate::storage::maintenance::collection::candidate::artifact::resume::active) fn unlink(
        mut self,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        match std::mem::replace(
            &mut self.handles.private,
            Err(std::io::ErrorKind::NotFound.into()),
        ) {
            Ok(payload) => self.prepare_payload(payload, true, LeafAction::UnlinkPayload, report),
            Err(error) if absent(&error) => self
                .resumed
                .advance(RetirementStage::PayloadGone, None)
                .map(Some),
            Err(error) => Err(io(error)),
        }
    }
}
