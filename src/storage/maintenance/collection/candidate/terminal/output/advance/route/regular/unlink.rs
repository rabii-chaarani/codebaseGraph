use super::{absent, Apply, CandidateReport, FixedControlError, MutationGrant};

impl Apply<'_> {
    pub(super) fn unlink_payload(
        &self,
        private: &[u8],
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        let file = match self.root.open_existing(private) {
            Ok(file) => file,
            Err(error) if absent(&error) => return Ok(()),
            Err(error) => return Err(error.into()),
        };
        self.verify_file(&file)?;
        grant.check_time()?;
        self.root
            .unlink_file(private, self.work.origin.binding.output)?;
        self.root.sync_namespace()?;
        report.mutated_entries += 1;
        report.reclaimed_entries += 1;
        report.reclaimed_bytes = report
            .reclaimed_bytes
            .saturating_add(self.work.payload.length);
        Ok(())
    }
}
