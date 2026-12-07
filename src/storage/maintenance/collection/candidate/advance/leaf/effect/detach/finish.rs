use super::Effect;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;

impl Effect<'_, '_> {
    pub(super) fn finish_rename(
        &mut self,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        let leaf = self.plan.leaf;
        let directory = &self.source.directory;
        grant.check_time()?;
        let moved = self.root.open_readonly_file(&leaf.tombstone())?;
        self.plan.observe_rename(&moved)?;
        grant.check_time()?;
        directory.sync_namespace()?;
        grant.check_time()?;
        self.root.sync_namespace()?;
        #[cfg(all(test, debug_assertions))]
        {
            use crate::storage::maintenance::collection::candidate::{fault, CandidateFault};
            fault::reach(leaf.scope.root, CandidateFault::AfterDetach)?;
        }
        Ok(())
    }
}
