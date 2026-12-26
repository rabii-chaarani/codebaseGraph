use std::fs::File;

use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::errors::fixed_invalid;
use super::Transport;

mod write;

impl Transport {
    pub(in crate::storage::maintenance::lifecycle::workspace_gate) fn run(
        &mut self,
        root: &RootedDirectory,
        selector: &File,
        start: usize,
        end: usize,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        for index in start..end {
            grant.check_time()?;
            let step = self.writes.steps[index]
                .as_ref()
                .ok_or_else(fixed_invalid)?;
            let image = &self.writes.bytes.as_slice()[step.start..step.start + step.len];
            write::apply(&self.binding, root, selector, step, image, grant)?;
        }
        Ok(())
    }
}
