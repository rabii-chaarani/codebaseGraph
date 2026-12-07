mod detach;
mod gone;
mod unlink;

use super::super::super::names::workspace_tombstone;
use super::{Apply, CandidateReport, FixedControlError, MutationGrant};
use crate::storage::maintenance::collection::candidate::absent;

impl Apply<'_> {
    pub(super) fn regular(
        &mut self,
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        let private = workspace_tombstone(self.work.origin.binding.operation);
        match self.work.stage {
            0 => self.append(grant),
            1 => {
                if self.ensure_detached(&private, grant, report)? {
                    self.append(grant)?;
                }
                Ok(())
            }
            2 => {
                self.unlink_payload(&private, grant, report)?;
                self.append(grant)
            }
            3 => {
                self.payload_is_gone(&private)?;
                self.unlink_receipt(grant, report)
            }
            _ => Err(Self::invalid()),
        }
    }
}
