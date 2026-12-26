mod frame;
mod scope;

use super::super::super::deferred;
use super::open::{CandidateLeaf, Handles};
use super::{ArtifactSlot, CandidateError, CandidateReport, Probe};
use crate::storage::maintenance::lifecycle::origin::OriginFacts;

impl Probe<'_> {
    pub(super) fn admit_selected(
        &self,
        slot: &mut ArtifactSlot,
        leaf: CandidateLeaf,
        handles: &Handles,
        report: &mut CandidateReport,
    ) -> Result<(), CandidateError> {
        let Some((origin, receipt)) = leaf.inspect(self, slot, handles)? else {
            report.unknown = true;
            report.reasons |= 1;
            return Ok(());
        };
        scope::check(&origin, slot.metadata.origin_scope())?;
        let (complete, referenced) = self.reference_status(leaf.key)?;
        if !complete {
            deferred(report, 1);
        } else if referenced {
            report.reasons |= 1 << 1;
        } else {
            slot.control.leaf = Some(frame::intent(self, slot, leaf, origin, receipt)?);
            report.pending = true;
            report.reasons |= 1 << 7;
        }
        Ok(())
    }
}
