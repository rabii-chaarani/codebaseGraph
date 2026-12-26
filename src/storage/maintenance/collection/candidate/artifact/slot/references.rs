use super::super::super::{reference, CandidateError};
use super::Probe;
use crate::storage::maintenance::collection::references::prepare_artifact_references;

impl Probe<'_> {
    pub(in crate::storage::maintenance::collection::candidate::artifact) fn reference_status(
        &self,
        key: [u8; 32],
    ) -> Result<(bool, bool), CandidateError> {
        let facts = prepare_artifact_references(
            self.target,
            self.domain,
            self.expected,
            key,
            self.memory,
            self.cancel,
        )
        .map_err(reference)?;
        Ok((facts.complete, facts.referenced))
    }
}
