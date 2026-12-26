mod registry;

use super::{CandidateError, CandidateReport, Search, Work, WorkCategory};

impl Search<'_> {
    pub(super) fn registries(
        &self,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        let state = Some(self.target.state_root.as_path());
        for pass in 0..2 {
            if pass == 1 && self.after.is_none() {
                break;
            }
            let registries = [
                (1, self.domain.workspace_registry(1, state)),
                (2, self.domain.workspace_registry(2, state)),
                (3, self.domain.workspace_registry(3, state)),
            ];
            for (kind, base) in registries {
                if (self.category == WorkCategory::Phase) != (kind == 3) {
                    continue;
                }
                if let Some(base) = base {
                    if let Some(candidate) = self.registry(kind, &base, pass, report)? {
                        return Ok(Some(candidate));
                    }
                }
            }
        }
        Ok(None)
    }
}
