use super::super::absent;
use super::{Apply, CandidateReport, FixedControlError, MutationGrant};

impl Apply<'_> {
    pub(in crate::storage::maintenance::collection::candidate::terminal::output::advance::route::fifo::unix) fn unlink_private_fifo(
        &self,
        pin: &[u8],
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        let id = self.work.origin.binding.output;
        match self.registry.open_pinned_fifo(pin, id, 1) {
            Ok(_held) => {
                grant.check_time()?;
                self.registry.unlink_pinned_fifo(pin, id, 1)?;
                self.registry.sync_namespace()?;
                report.mutated_entries += 1;
                report.reclaimed_entries += 1;
            }
            Err(error) if absent(&error) => {}
            Err(error) => return Err(error.into()),
        }
        Ok(())
    }
}
