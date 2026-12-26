mod selection;

use super::super::super::super::{io, locks, RootedDirectory};
use super::{CandidateError, CandidateReport, Search, Work};
use std::path::Path;

impl Search<'_> {
    pub(super) fn registry(
        &self,
        kind: u8,
        base: &Path,
        pass: u8,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        let Ok(id) = locks::path_identity(base) else {
            return Ok(None);
        };
        let root = RootedDirectory::open_readonly_root(base, id).map_err(io)?;
        let mut names = selection::Selection::new(self, kind, pass);
        while let Some(name) = names.next(&root)? {
            if (self.cancel)() {
                return Err(CandidateError::Cancelled);
            }
            let name = std::str::from_utf8(name).map_err(|_| CandidateError::InvalidEvidence)?;
            if let Some(work) = self.prepare(&base.join(name), report)? {
                return Ok(Some(work));
            }
        }
        Ok(None)
    }
}
