use super::Effect;
use crate::storage::locks::is_directory_not_empty;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::CandidateReport;

impl Effect<'_, '_> {
    pub(super) fn remove_source_directory(
        &self,
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        let leaf = self.plan.leaf;
        let parent = self.source.parent(self.root);
        grant.check_time()?;
        // Unknown siblings keep their public directory; the OS checks atomic emptiness.
        match parent.remove_empty_directory(self.source.name(leaf), leaf.directory) {
            Ok(()) => {
                grant.check_time()?;
                parent.sync_namespace()?;
            }
            Err(error) if is_directory_not_empty(&error) => {
                report.unknown = true;
                report.reasons |= 1;
            }
            Err(error) => return Err(error.into()),
        }
        Ok(())
    }
}
