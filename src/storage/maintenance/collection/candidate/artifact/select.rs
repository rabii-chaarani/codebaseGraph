mod find;
mod open;
mod receipt;

use super::super::{CandidateError, CandidateReport, Work};
use super::journal::metadata_work;
use super::slot::{ArtifactSlot, Probe};
use crate::storage::maintenance::WorkCategory;

impl Probe<'_> {
    #[inline(never)]
    pub(super) fn select(
        &self,
        mut slot: ArtifactSlot,
        category: Option<WorkCategory>,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        let Some(chosen) = find::after(&mut slot, category, self.cancel, report)? else {
            return Ok(None);
        };
        let leaf = open::CandidateLeaf::new(chosen)?;
        let handles = leaf.open(&slot)?;
        self.admit_selected(&mut slot, leaf, &handles, report)?;
        let work = metadata_work(slot.metadata, &slot.control, self.memory, None)?;
        if (self.cancel)() {
            return Err(CandidateError::Cancelled);
        }
        Ok(Some(work))
    }
}
