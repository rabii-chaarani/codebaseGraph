mod recovery;

use super::super::super::{boxed_canonical, boxed_metadata, deferred};
use super::{CandidateError, CandidateReport, Probe, Work, WorkCategory};

impl Probe<'_> {
    pub(super) fn prepare_slot(
        &self,
        category: Option<WorkCategory>,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        let Ok(ready) = boxed_canonical(self.target, self.domain, self.expected, self.memory)
        else {
            deferred(report, 2);
            return Ok(None);
        };
        let scope = ready.origin_scope();
        #[cfg(all(test, debug_assertions))]
        if super::super::super::fault::paused(scope.root) {
            deferred(report, 7);
            return Ok(None);
        }
        let Ok(metadata) = boxed_metadata(self.target, &scope, self.memory) else {
            deferred(report, 7);
            return Ok(None);
        };
        if let Some(update) = recovery::prepare(&metadata, self.memory)? {
            deferred(report, 7);
            return recovery::package(metadata, update, self.memory).map(Some);
        }
        self.route(ready, metadata, category, report)
    }
}
