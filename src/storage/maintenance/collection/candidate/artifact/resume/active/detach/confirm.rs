use super::super::super::super::super::{evidence, locks};
use super::{Active, CandidateError};
use std::fs::File;

impl Active<'_> {
    pub(super) fn confirm_detach(&self, file: &File) -> Result<(), CandidateError> {
        let expected = self.resumed.leaf.payload;
        if locks::file_identity(file).map_err(evidence)? != expected {
            return Err(CandidateError::Stale);
        }
        if self
            .handles
            .public
            .as_ref()
            .is_ok_and(|public| locks::file_identity(public).ok() == Some(expected))
        {
            return Err(CandidateError::InvalidEvidence);
        }
        self.verify_payload(file, true, false)?;
        Ok(())
    }
}
