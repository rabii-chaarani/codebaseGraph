mod stamp;

use super::{Apply, CandidateReport, FixedControlError, MutationGrant};

impl Apply<'_> {
    pub(super) fn rename_payload(
        &self,
        private: &[u8],
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        let binding = self.work.origin.binding;
        let source = self.work.source.name();
        let file = self.parent.open_existing(source)?;
        self.verify_file(&file)?;
        grant.check_time()?;
        self.parent.rename_no_replace(
            source,
            self.root,
            private,
            binding.output,
            crate::storage::locks::FixedControlKind::File,
        )?;
        self.parent.sync_namespace()?;
        self.root.sync_namespace()?;
        let moved = self.root.open_readonly_file(private)?;
        self.verify_own_rename(&moved)?;
        report.mutated_entries += 1;
        Ok(())
    }
}
