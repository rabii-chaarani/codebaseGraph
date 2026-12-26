use super::super::super::{CandidateError, Work};
use super::super::slot::Probe;

impl Probe<'_> {
    pub(super) fn check_cancel(&self, work: Work) -> Result<Option<Work>, CandidateError> {
        if (self.cancel)() {
            return Err(CandidateError::Cancelled);
        }
        Ok(Some(work))
    }
}
