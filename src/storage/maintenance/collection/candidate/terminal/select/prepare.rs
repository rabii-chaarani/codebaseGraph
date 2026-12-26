mod pending;
mod removal;

use super::super::super::{deferred, prepare_terminal_output};
use super::{CandidateError, CandidateReport, Search, Work};
use crate::storage::maintenance::lifecycle::controls::prepare_terminal_workspace_boxed;
use std::path::Path;

pub(super) use pending::pending;

impl Search<'_> {
    pub(super) fn prepare(
        &self,
        path: &Path,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        let ready = match prepare_terminal_workspace_boxed(path, self.domain, self.memory) {
            Ok(ready) => ready,
            Err(error) => {
                trace(path, "workspace rejected", Some(&error));
                deferred(report, 2);
                return Ok(None);
            }
        };
        if let Some(work) = prepare_terminal_output(ready, self.memory, self.cancel, report)? {
            trace(path, "selected output", None);
            return Ok(Some(Work::Terminal(work)));
        }
        trace(path, "has no output", None);
        self.prepare_removal(path, report)
    }
}

fn trace(path: &Path, message: &str, error: Option<&dyn std::fmt::Debug>) {
    #[cfg(test)]
    if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
        match error {
            Some(error) => eprintln!(
                "terminal candidate {message}: {}: {error:?}",
                path.display()
            ),
            None => eprintln!("terminal candidate {message}: {}", path.display()),
        }
    }
    let _ = (path, message, error);
}
