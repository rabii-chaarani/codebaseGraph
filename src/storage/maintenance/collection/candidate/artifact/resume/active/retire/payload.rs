use super::super::super::super::super::{deferred, LeafAction};
use super::super::Active;
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport, Work};
mod pin;

use std::fs::File;

impl Active<'_> {
    pub(in crate::storage::maintenance::collection::candidate::artifact::resume::active) fn prepare_payload(
        self,
        payload: File,
        detached: bool,
        action: LeafAction,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        let nonce = self.verify_payload(&payload, detached, true)?;
        let (complete, referenced) = self.resumed.probe.reference_status(self.resumed.leaf.key)?;
        if !complete || referenced {
            deferred(report, 1);
            return Ok(None);
        }
        self.with_checked_payload(payload, nonce, action)
    }
}
