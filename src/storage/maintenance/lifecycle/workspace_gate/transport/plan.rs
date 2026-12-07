use crate::storage::locks::FixedControlError;

use super::super::errors::fixed_invalid;
use super::super::record::RemovalState;
use super::Transport;

impl Transport {
    pub(in crate::storage::maintenance::lifecycle::workspace_gate) fn plan(
        &mut self,
        state: RemovalState,
    ) -> Result<(), FixedControlError> {
        let generation = self
            .commit
            .generation
            .checked_add(1)
            .ok_or_else(fixed_invalid)?;

        self.commit =
            self.writes
                .stage_slot(&self.binding.incarnation, self.commit, state, generation)?;
        self.writes
            .push_commit(&self.binding.incarnation, self.commit)?;
        Ok(())
    }
}
