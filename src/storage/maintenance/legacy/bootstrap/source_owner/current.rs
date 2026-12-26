mod gate;
#[cfg(test)]
mod trace;

use super::super::LegacySourceOwner;
use super::names;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem, RootedDirectory};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::guard::invalid;

impl LegacySourceOwner {
    pub(crate) fn is_current(&self, memory: &CleanupMemory) -> Result<bool, FixedControlError> {
        let _floor = memory.reserve(24576).map_err(FixedControlError::Resource)?;
        let parent = self
            .state_path
            .parent()
            .ok_or_else(|| invalid(Problem::InvalidRecord))?;
        let root = RootedDirectory::open_readonly_root(parent, self.binding.root)?;
        let gate = gate::read(&self.gate_path)?;
        let names = names::for_source(self.staging, self.binding.kind);
        let gate_file = root.open_readonly_file(names.gate)?;
        let state = root.open_readonly_file(names.state)?;
        let current = self.matches_current_files(&root, &gate_file, &state);
        #[cfg(test)]
        trace::current(self, &current);
        Ok(current.is_ok()
            && gate.identity().map_err(|_| invalid(Problem::Changed))? == self.binding.gate)
    }
}
