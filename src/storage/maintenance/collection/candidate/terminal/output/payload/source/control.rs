use super::Source;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::candidate::terminal::output::names::workspace_file_matches;
use crate::storage::maintenance::collection::candidate::{io, CandidateError};
use crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts;

impl Source {
    pub(super) fn select_control(
        &mut self,
        parent: &RootedDirectory,
        origin: &WorkspaceOriginFacts,
    ) -> Result<bool, CandidateError> {
        let binding = origin.binding;
        for name in [
            &binding.name[..usize::from(binding.name_len)],
            &origin.intended_name[..usize::from(origin.intended_name_len)],
        ] {
            if workspace_file_matches(parent, name, binding.output, binding.operation)
                .map_err(io)?
            {
                self.name = [0; 255];
                self.name[..name.len()].copy_from_slice(name);
                self.length = name.len() as u8;
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl Source {
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) fn name(
        &self,
    ) -> &[u8] {
        &self.name[..usize::from(self.length)]
    }
}
