mod private;

use super::{Apply, CandidateReport, FixedControlError, MutationGrant};

impl Apply<'_> {
    pub(super) fn unlink_public_fifo(
        &self,
        pin: &[u8],
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        let id = self.work.origin.binding.output;
        let source = self.work.source.name();
        match self.parent.open_pinned_fifo(source, id, 2) {
            Ok(_held) => {
                let _pin = self.registry.open_pinned_fifo(pin, id, 2)?;
                grant.check_time()?;
                self.parent.unlink_pinned_fifo(source, id, 2)?;
                self.parent.sync_namespace()?;
                report.mutated_entries += 1;
                report.reclaimed_entries += 1;
            }
            Err(_) => {
                // A foreign public replacement is retained with the remaining private pin.
                let _pin = self.registry.open_pinned_fifo(pin, id, 1)?;
            }
        }
        Ok(())
    }
}
