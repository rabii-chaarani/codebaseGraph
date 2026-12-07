use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

use super::super::super::prepared::PreparedWorkspaceRemoval;
use super::super::result::PreparedRemoval;
use super::{source, Assembly};

impl Assembly<'_> {
    pub(super) fn build(self, memory: &CleanupMemory) -> PreparedRemoval {
        let initial = self.intent.terminal.is_some();
        MemoryBox::new(
            PreparedWorkspaceRemoval {
                paths: source::paths(
                    self.root,
                    self.site.parent,
                    self.authority.parent_root,
                    self.authority.gate,
                ),
                gate_stamp: self.authority.gate_stamp,
                spec: self.intent.spec,
                transport: self.authority.transport,
                initial,
                usable: true,
                observed: self.observed.stamps,
                present_now: self.observed.present,
                root_was_present: self.observed.directory.is_some(),
                epoch: self.budget.epoch,
                scratch: self.budget.scratch,
                visit: self.budget.visit,
                _pins: source::pins(&self.site.directory, self.observed.directory.as_ref())?,
                _memory: self.budget.reservation,
            },
            memory,
        )
        .map_err(FixedControlError::Resource)
    }
}
