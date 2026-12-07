mod proof;
use super::{absent, Apply, CandidateReport, FixedControlError, MutationGrant};

impl Apply<'_> {
    pub(super) fn remove_empty_directory(
        &self,
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        let binding = self.work.origin.binding;
        let source = self.work.source.name();
        let directory = match self.parent.open_directory(source) {
            Ok(directory) => directory,
            Err(error) if absent(&error) => return Ok(()),
            Err(error) => return Err(error.into()),
        };
        let _held = self.verify_directory(&directory)?;
        grant.check_time()?;
        // The OS checks atomic emptiness, preserving unknown concurrent children.
        self.parent.remove_empty_directory(source, binding.output)?;
        self.parent.sync_namespace()?;
        report.mutated_entries += 1;
        report.reclaimed_entries += 1;
        Ok(())
    }
}
