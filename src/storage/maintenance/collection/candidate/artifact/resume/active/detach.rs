mod confirm;
mod public;

use super::super::super::super::{absent, io};
use super::Active;
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport, Work};
use crate::storage::maintenance::collection::journal::RetirementStage;

impl Active<'_> {
    pub(super) fn detach(
        mut self,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        // Move the open outcome without dropping the other evidence handles early.
        match std::mem::replace(
            &mut self.handles.private,
            Err(std::io::ErrorKind::NotFound.into()),
        ) {
            Ok(payload) => {
                self.confirm_detach(&payload)?;
                self.resumed
                    .advance(RetirementStage::Detached, None)
                    .map(Some)
            }
            Err(error) if absent(&error) => self.prepare_detach(report),
            Err(error) => Err(io(error)),
        }
    }
}
