use super::super::super::names::{
    workspace_control_present, workspace_file_matches, workspace_tombstone,
};
use super::{Apply, CandidateReport, FixedControlError, MutationGrant};

impl Apply<'_> {
    pub(in crate::storage::maintenance::collection::candidate::terminal::output::advance) fn receipt_only(
        &self,
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        // A sealed root control remains available to the fixed-name root removal.
        if !self.work.source.root_metadata_receipt && self.payload_present()? {
            return Err(Self::invalid());
        }
        self.unlink_receipt(grant, report)
    }

    fn payload_present(&self) -> std::io::Result<bool> {
        let origin = &self.work.origin;
        if origin.control {
            return workspace_control_present(self.parent, origin);
        }
        let binding = origin.binding;
        Ok(workspace_file_matches(
            self.parent,
            self.work.source.name(),
            binding.output,
            binding.operation,
        )? || workspace_file_matches(
            self.root,
            &workspace_tombstone(binding.operation),
            binding.output,
            binding.operation,
        )?)
    }
}
