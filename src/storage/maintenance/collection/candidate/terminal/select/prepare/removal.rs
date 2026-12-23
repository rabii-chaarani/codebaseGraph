use super::super::super::super::admission;
use super::{
    pending, prepare_terminal_workspace_boxed, trace, CandidateError, CandidateReport, Path,
    Search, Work,
};

impl Search<'_> {
    pub(super) fn prepare_removal(
        &self,
        path: &Path,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        let terminal =
            prepare_terminal_workspace_boxed(path, self.domain, self.memory).map_err(admission)?;
        if self.domain.managed_run_waits_for_phases(path) {
            super::deferred(report, 2);
            return Ok(None);
        }
        match pending::boxed_workspace_removal(path, self.domain, &terminal, self.memory) {
            Ok(removal) => {
                report.pending = true;
                report.reasons |= 1 << 7;
                Ok(Some(Work::WorkspaceRoot {
                    terminal: Some(terminal),
                    removal,
                }))
            }
            Err(error) => {
                trace(path, "root removal rejected", Some(&error));
                Ok(None)
            }
        }
    }
}

#[cfg(test)]
mod tests;
