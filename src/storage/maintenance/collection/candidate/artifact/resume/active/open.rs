mod missing;

use super::super::super::journal::verify_stream;
use super::{Active, Handles, Resume};
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport, Work};

impl Resume<'_> {
    pub(in crate::storage::maintenance::collection::candidate::artifact::resume) fn active(
        self,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        let stream_stamp = verify_stream(&self.slot.root, &self.leaf)?;
        let Some(handles) = Handles::open(&self)? else {
            return self.finished_without_directory();
        };
        Active {
            resumed: self,
            handles,
            stream_stamp,
        }
        .dispatch(report)
    }
}
