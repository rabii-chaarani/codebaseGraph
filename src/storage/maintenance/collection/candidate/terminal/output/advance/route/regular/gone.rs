use super::super::super::super::names::workspace_file_matches;
use super::{Apply, FixedControlError};

impl Apply<'_> {
    pub(super) fn payload_is_gone(&self, private: &[u8]) -> Result<(), FixedControlError> {
        let binding = self.work.origin.binding;
        if workspace_file_matches(self.root, private, binding.output, binding.operation)?
            || workspace_file_matches(
                self.parent,
                self.work.source.name(),
                binding.output,
                binding.operation,
            )?
        {
            return Err(Self::invalid());
        }
        Ok(())
    }
}
