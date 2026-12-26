use super::super::FixedControlError;
use super::TerminalScopeFrame;
use crate::storage::locks::{FixedControlScratch, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::controls::terminal_invalid;

mod lock;

impl TerminalScopeFrame {
    pub(in super::super) fn check(
        &self,
        scratch: &mut FixedControlScratch,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        grant.take_entries(2)?;
        if RootedDirectory::open_fixed(&self.root, self.scope.root, false, scratch)?.identity()
            != self.scope.root
            || RootedDirectory::open_fixed(&self.parent, self.scope.registry, false, scratch)?
                .identity()
                != self.scope.registry
        {
            return Err(terminal_invalid());
        }
        if let Some(barrier) = &self.barrier_directory {
            barrier.check(scratch, grant)?;
        }
        self.files.check(scratch, grant)
    }
}
