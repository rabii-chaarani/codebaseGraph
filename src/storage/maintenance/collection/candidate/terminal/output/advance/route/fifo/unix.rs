mod unlink;

use super::super::{Apply, CandidateReport, FixedControlError, MutationGrant};
use crate::storage::maintenance::collection::candidate::absent;
use crate::storage::maintenance::lifecycle::controls::workspace_fifo_pin_name;

impl Apply<'_> {
    pub(in crate::storage::maintenance::collection::candidate::terminal::output::advance::route) fn fifo(
        &mut self,
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        let pin = workspace_fifo_pin_name(&self.work.origin.binding);
        match self.work.stage {
            0 => self.append(grant),
            1 => {
                self.unlink_public_fifo(&pin, grant, report)?;
                self.append(grant)
            }
            2 => {
                self.unlink_private_fifo(&pin, grant, report)?;
                self.append(grant)
            }
            3 => {
                self.fifo_is_gone(&pin)?;
                self.unlink_receipt(grant, report)
            }
            _ => Err(Self::invalid()),
        }
    }

    fn fifo_is_gone(&self, pin: &[u8]) -> Result<(), FixedControlError> {
        match self
            .registry
            .open_pinned_fifo(pin, self.work.origin.binding.output, 1)
        {
            Err(error) if absent(&error) => Ok(()),
            _ => Err(Self::invalid()),
        }
    }
}
