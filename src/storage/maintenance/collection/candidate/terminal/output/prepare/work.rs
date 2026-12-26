mod parent;
mod state;

use super::super::payload;
use super::super::receipt;
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::collection::candidate::terminal::output::context::Context;
use crate::storage::maintenance::collection::candidate::terminal::output::work::TerminalWork;
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport};
use crate::storage::maintenance::lifecycle::controls::PreparedTerminalWorkspace;

impl Context<'_> {
    pub(super) fn prepare_work(
        &self,
        ready: MemoryBox<PreparedTerminalWorkspace>,
        name: [u8; 64],
        receipt: &receipt::Snapshot<'_>,
        report: &mut CandidateReport,
    ) -> Result<Option<MemoryBox<TerminalWork>>, CandidateError> {
        let Some(parent) = self.reopen_parent(receipt.origin.binding.parent)? else {
            return Ok(None);
        };
        let parent_ref = parent.directory.as_ref().unwrap_or(self.root);
        let Some(payload) = payload::observe(self, parent_ref, receipt, &ready, report)? else {
            return Ok(None);
        };
        let mut work = state::construct(self, ready, name, parent.path, receipt, payload)?;
        if !work.resume_receipt(receipt.tail, report)? {
            return Ok(None);
        }
        Ok(Some(work))
    }
}
