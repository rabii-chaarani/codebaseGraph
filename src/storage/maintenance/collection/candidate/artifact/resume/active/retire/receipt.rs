mod paths;
mod verify;

use super::super::super::super::super::{absent, deferred, io};
use super::super::Active;
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport, Work};
use crate::storage::maintenance::lifecycle::origin::ORIGIN_NAME;

impl Active<'_> {
    pub(in crate::storage::maintenance::collection::candidate::artifact::resume::active) fn receipt(
        self,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        if !paths::both_absent(self.handles.public, self.handles.private)? {
            deferred(report, 5);
            return Ok(None);
        }
        match self.handles.directory.open_readonly_file(ORIGIN_NAME) {
            Ok(file) => verify::prepare(
                self.resumed,
                &self.handles.directory,
                self.stream_stamp,
                file,
            ),
            Err(error) if absent(&error) => self.resumed.complete_leaf().map(Some),
            Err(error) => Err(io(error)),
        }
    }
}
